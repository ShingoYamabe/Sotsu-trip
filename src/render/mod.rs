//! 現状まとめ画像。SVGをテンプレートで組み立て、resvgでPNG化する(仮置き)。
//! 日本語フォント(Noto Sans JPなど)を assets/fonts に同梱すること。
use crate::summary::{Answer, Snapshot};
use anyhow::{anyhow, Result};
use std::path::Path;

const FONT: &str = "Noto Sans JP";
const NAME_W: u32 = 180;
const CELL_W: u32 = 56;
const ROW_H: u32 = 36;
const PAD: u32 = 24;

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// スナップショットからSVG文字列を作る(純粋関数。テスト対象)。
pub fn build_svg(s: &Snapshot) -> String {
    let cols = s.dates.len().max(1) as u32;
    let rows = s.rows.len() as u32;
    let width = PAD * 2 + NAME_W + CELL_W * cols;
    let matrix_top = PAD + 48;
    let matrix_h = ROW_H * (rows + 2); // ヘッダ + 参加者 + 集計
    let list_top = matrix_top + matrix_h + 32;
    // 下段: 候補地・決定事項・未決定事項(1行24px)
    let lines = s.places.len() as u32 + s.decided.len() as u32 + s.undecided.len() as u32 + 3;
    let height = list_top + lines * 24 + PAD;

    let mut o = String::new();
    o.push_str(&format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}" font-family="{FONT}">"##
    ));
    o.push_str(r##"<rect width="100%" height="100%" fill="#ffffff"/>"##);
    o.push_str(&format!(
        r##"<text x="{PAD}" y="{}" font-size="24" font-weight="bold" fill="#222">卒業旅行 現状まとめ</text>"##,
        PAD + 24
    ));

    // ヘッダ(日付)
    for (i, d) in s.dates.iter().enumerate() {
        let x = PAD + NAME_W + CELL_W * i as u32 + CELL_W / 2;
        o.push_str(&format!(
            r##"<text x="{x}" y="{}" font-size="13" text-anchor="middle" fill="#444">{}</text>"##,
            matrix_top + 24,
            esc(d.get(5..).unwrap_or(d)) // MM-DD
        ));
    }
    // 参加者行
    for (r, row) in s.rows.iter().enumerate() {
        let y = matrix_top + ROW_H * (r as u32 + 1) + 24;
        o.push_str(&format!(
            r##"<text x="{PAD}" y="{y}" font-size="15" fill="#222">{}</text>"##,
            esc(&row.display_name)
        ));
        for (c, a) in row.cells.iter().enumerate() {
            let x = PAD + NAME_W + CELL_W * c as u32 + CELL_W / 2;
            let color = match a {
                Answer::Yes => "#1a7f37",
                Answer::Maybe => "#b08800",
                Answer::No => "#999999",
            };
            o.push_str(&format!(
                r##"<text x="{x}" y="{y}" font-size="18" text-anchor="middle" fill="{color}">{}</text>"##,
                a.symbol()
            ));
        }
    }
    // 集計行
    let ty = matrix_top + ROW_H * (rows + 1) + 24;
    o.push_str(&format!(
        r##"<text x="{PAD}" y="{ty}" font-size="13" fill="#444">集計(○/△)</text>"##
    ));
    for (c, t) in s.tallies.iter().enumerate() {
        let x = PAD + NAME_W + CELL_W * c as u32 + CELL_W / 2;
        o.push_str(&format!(
            r##"<text x="{x}" y="{ty}" font-size="13" text-anchor="middle" fill="#444">{}/{}</text>"##,
            t.yes, t.maybe
        ));
    }

    // 下段
    let mut y = list_top;
    let mut line = |o: &mut String, text: String, bold: bool| {
        let w = if bold { "bold" } else { "normal" };
        o.push_str(&format!(
            r##"<text x="{PAD}" y="{y}" font-size="14" font-weight="{w}" fill="#222">{}</text>"##,
            esc(&text)
        ));
        y += 24;
    };
    line(&mut o, format!("候補地({}件)", s.places.len()), true);
    for p in &s.places {
        line(&mut o, format!("・{}({})", p.name, p.created_by_name), false);
    }
    line(&mut o, "決定事項".into(), true);
    for (k, v) in &s.decided {
        line(&mut o, format!("・{k}: {v}"), false);
    }
    line(&mut o, "未決定事項".into(), true);
    for u in &s.undecided {
        line(&mut o, format!("・{u}"), false);
    }

    o.push_str("</svg>");
    o
}

/// SVG→PNG。重いのでtokioではspawn_blockingから呼ぶこと。
/// TODO: フォントDBは起動時に1回だけ読み込んで使い回す。
pub fn render_status_png(s: &Snapshot, font_dir: &Path) -> Result<Vec<u8>> {
    let svg = build_svg(s);
    let mut opt = resvg::usvg::Options::default();
    opt.fontdb_mut().load_fonts_dir(font_dir);
    opt.font_family = FONT.to_string();
    let tree = resvg::usvg::Tree::from_str(&svg, &opt)?;
    let size = tree.size().to_int_size();
    let mut pixmap = resvg::tiny_skia::Pixmap::new(size.width(), size.height())
        .ok_or_else(|| anyhow!("画像サイズが不正です"))?;
    resvg::render(&tree, resvg::tiny_skia::Transform::default(), &mut pixmap.as_mut());
    Ok(pixmap.encode_png()?)
}

/// spawn_blockingで包んだ版。コマンドや固定メッセージ更新からはこちらを使う。
pub async fn render_status_png_async(s: &Snapshot, font_dir: &Path) -> Result<Vec<u8>> {
    let s = s.clone();
    let dir = font_dir.to_path_buf();
    tokio::task::spawn_blocking(move || render_status_png(&s, &dir)).await?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn svg_escapes_and_includes_names() {
        let mut s = Snapshot::default();
        s.places.push(crate::summary::PlaceSummary {
            name: "<京都&奈良>".into(),
            created_by_name: "A".into(),
        });
        let svg = build_svg(&s);
        assert!(svg.contains("&lt;京都&amp;奈良&gt;"));
        assert!(svg.starts_with("<svg"));
    }

    // TODO: 日本語の文字化け確認(フォント同梱後にPNG化して目視)、候補日25件×参加者多数のレイアウト
}
