//! 入力検証(長さ・形式)。純粋関数なので単体テストしやすい。
use chrono::NaiveDate;

pub const MAX_DATE_OPTIONS: usize = 25; // Discordのセレクト上限
pub const NAME_MAX: usize = 100;
pub const URL_MAX: usize = 500;
pub const ADDRESS_MAX: usize = 200;
pub const SUMMARY_MAX: usize = 1000;
pub const NOTE_MAX: usize = 500;

fn too_long(label: &str, s: &str, max: usize) -> Option<String> {
    (s.chars().count() > max).then(|| format!("{label}は{max}文字以内にしてください。"))
}

pub fn validate_place(
    name: &str,
    url: &str,
    address: &str,
    summary: &str,
    note: &str,
) -> Result<(), String> {
    if name.trim().is_empty() {
        return Err("名称は必須です。".into());
    }
    if let Some(e) = too_long("名称", name, NAME_MAX)
        .or_else(|| too_long("URL", url, URL_MAX))
        .or_else(|| too_long("所在地", address, ADDRESS_MAX))
        .or_else(|| too_long("概要", summary, SUMMARY_MAX))
        .or_else(|| too_long("備考", note, NOTE_MAX))
    {
        return Err(e);
    }
    let url = url.trim();
    if !url.is_empty() && !(url.starts_with("https://") || url.starts_with("http://")) {
        return Err("URLは http:// または https:// で始めてください。".into());
    }
    Ok(())
}

/// 候補日の入力(例: "2027-03-10, 2027-03-11")を検証して日付一覧にする。
pub fn parse_date_options(input: &str, existing: usize) -> Result<Vec<NaiveDate>, String> {
    let mut out: Vec<NaiveDate> = Vec::new();
    for tok in input.split(|c: char| c == ',' || c == '、' || c.is_whitespace()) {
        let tok = tok.trim();
        if tok.is_empty() {
            continue;
        }
        let d = NaiveDate::parse_from_str(tok, "%Y-%m-%d")
            .map_err(|_| format!("日付の形式が不正です: {tok}(YYYY-MM-DD)"))?;
        if !out.contains(&d) {
            out.push(d);
        }
    }
    if out.is_empty() {
        return Err("候補日が入力されていません。".into());
    }
    if existing + out.len() > MAX_DATE_OPTIONS {
        return Err(format!("候補日は最大{MAX_DATE_OPTIONS}件です。"));
    }
    out.sort();
    Ok(out)
}

/// 文字数(バイトではなく文字)で切り詰め、超えたら末尾に「…」を付ける。
pub fn truncate_chars(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let mut t: String = s.chars().take(max.saturating_sub(1)).collect();
        t.push('…');
        t
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn truncate_works() {
        assert_eq!(super::truncate_chars("あいうえお", 3), "あい…");
        assert_eq!(super::truncate_chars("あい", 3), "あい");
    }

    use super::*;

    #[test]
    fn place_requires_name() {
        assert!(validate_place(" ", "", "", "", "").is_err());
    }

    #[test]
    fn place_rejects_bad_url() {
        assert!(validate_place("京都", "javascript:alert(1)", "", "", "").is_err());
        assert!(validate_place("京都", "https://example.com", "", "", "").is_ok());
    }

    #[test]
    fn place_counts_chars_not_bytes() {
        let name = "あ".repeat(NAME_MAX);
        assert!(validate_place(&name, "", "", "", "").is_ok());
        let name = "あ".repeat(NAME_MAX + 1);
        assert!(validate_place(&name, "", "", "", "").is_err());
    }

    #[test]
    fn dates_parse_dedup_sort() {
        let v = parse_date_options("2027-03-11, 2027-03-10、2027-03-11", 0).unwrap();
        assert_eq!(v.len(), 2);
        assert!(v[0] < v[1]);
    }

    #[test]
    fn dates_limit_25() {
        assert!(parse_date_options("2027-03-10", 25).is_err());
        assert!(parse_date_options("2027-03-10", 24).is_ok());
        assert!(parse_date_options("2027-13-40", 0).is_err());
    }
}
