//! /場所 追加・一覧・編集・削除
use super::{refresh_pinned, reply_ephemeral, send_notice};
use crate::{
    access, db,
    error::Error,
    notify::Notice,
    state::{AppContext, Context},
    validate::{truncate_chars, validate_place},
};
use poise::serenity_prelude as serenity;
use poise::Modal;
use std::time::Duration;

const PER_PAGE: usize = 4;

/// 入力欄は5つまで(Discordのモーダル上限)。
#[derive(Debug, poise::Modal)]
#[name = "候補地"]
struct PlaceModal {
    #[name = "名称"]
    #[placeholder = "例: 清水寺"]
    #[max_length = 100]
    name: String,
    #[name = "URL"]
    #[placeholder = "https://..."]
    #[max_length = 500]
    url: Option<String>,
    #[name = "所在地"]
    #[max_length = 200]
    address: Option<String>,
    #[name = "概要"]
    #[paragraph]
    #[max_length = 1000]
    summary: Option<String>,
    #[name = "備考"]
    #[paragraph]
    #[max_length = 500]
    note: Option<String>,
}

fn s(o: &Option<String>) -> String {
    o.as_deref().unwrap_or("").trim().to_string()
}

/// 行きたい場所の候補を管理する
#[poise::command(
    slash_command,
    guild_only,
    rename = "場所",
    subcommands("place_add", "place_list", "place_edit", "place_delete")
)]
pub async fn places(_ctx: Context<'_>) -> Result<(), Error> {
    Ok(())
}

/// 候補地を追加する(モーダルで入力)
#[poise::command(slash_command, guild_only, rename = "追加")]
pub async fn place_add(app: AppContext<'_>) -> Result<(), Error> {
    let ctx = Context::Application(app);
    // モーダルはすぐに返すので3秒制約に収まる
    let Some(m) = PlaceModal::execute(app).await? else {
        return Ok(()); // 入力されずに閉じられた
    };
    let (name, url, address, summary, note) = (m.name.trim().to_string(), s(&m.url), s(&m.address), s(&m.summary), s(&m.note));
    if let Err(msg) = validate_place(&name, &url, &address, &summary, &note) {
        return reply_ephemeral(ctx, format!("登録できませんでした: {msg}")).await;
    }

    let by = ctx.author().id.get().to_string();
    let id = db::insert_place(&ctx.data().db, &by, &name, &url, &address, &summary, &note).await?;
    reply_ephemeral(ctx, format!("候補地を追加しました(ID: {id})。")).await?;

    send_notice(ctx, Notice::PlaceAdded { name, by: ctx.author().display_name().to_string() }).await;
    refresh_pinned(ctx).await;
    Ok(())
}

fn place_body(p: &db::PlaceRow) -> String {
    let mut lines = Vec::new();
    if let Some(a) = &p.address {
        lines.push(format!("📍 {a}"));
    }
    if let Some(u) = &p.url {
        lines.push(format!("🔗 {u}")); // 画像内のURLはクリックできないのでEmbed本文に載せる
    }
    if let Some(t) = &p.summary {
        lines.push(truncate_chars(t, 300));
    }
    if let Some(n) = &p.note {
        lines.push(format!("備考: {}", truncate_chars(n, 150)));
    }
    lines.push(format!("登録: {}", p.created_by_name.as_deref().unwrap_or("不明")));
    truncate_chars(&lines.join("\n"), 1000) // フィールド値の上限は1024文字
}

fn page_embed(places: &[db::PlaceRow], page: usize, pages: usize) -> serenity::CreateEmbed {
    let mut e = serenity::CreateEmbed::new().title(format!(
        "候補地一覧({}/{}ページ・全{}件)",
        page + 1,
        pages,
        places.len()
    ));
    for p in places.chunks(PER_PAGE).nth(page).unwrap_or(&[]) {
        e = e.field(format!("#{} {}", p.id, p.name), place_body(p), false);
    }
    e.footer(serenity::CreateEmbedFooter::new("編集・削除は /場所 編集 /場所 削除 にIDを指定"))
}

fn page_buttons(prefix: &str, page: usize, pages: usize) -> Vec<serenity::CreateActionRow> {
    if pages <= 1 {
        return vec![];
    }
    vec![serenity::CreateActionRow::Buttons(vec![
        serenity::CreateButton::new(format!("{prefix}:prev")).label("◀ 前へ").disabled(page == 0),
        serenity::CreateButton::new(format!("{prefix}:next")).label("次へ ▶").disabled(page + 1 >= pages),
    ])]
}

/// 候補地を一覧表示する
#[poise::command(slash_command, guild_only, rename = "一覧")]
pub async fn place_list(ctx: Context<'_>) -> Result<(), Error> {
    let places = db::list_places(&ctx.data().db).await?;
    if places.is_empty() {
        return reply_ephemeral(ctx, "候補地はまだありません。`/場所 追加` で登録してください。").await;
    }
    let pages = places.len().div_ceil(PER_PAGE);
    let prefix = ctx.id().to_string();
    let mut page = 0usize;

    let handle = ctx
        .send(
            poise::CreateReply::default()
                .embed(page_embed(&places, page, pages))
                .components(page_buttons(&prefix, page, pages))
                .ephemeral(true),
        )
        .await?;
    if pages <= 1 {
        return Ok(());
    }

    loop {
        let p = prefix.clone();
        let Some(press) = serenity::ComponentInteractionCollector::new(ctx)
            .author_id(ctx.author().id)
            .filter(move |i| i.data.custom_id.starts_with(&p))
            .timeout(Duration::from_secs(300))
            .await
        else {
            break;
        };
        if press.data.custom_id.ends_with(":next") {
            page = (page + 1).min(pages - 1);
        } else {
            page = page.saturating_sub(1);
        }
        press
            .create_response(
                ctx,
                serenity::CreateInteractionResponse::UpdateMessage(
                    serenity::CreateInteractionResponseMessage::new()
                        .embed(page_embed(&places, page, pages))
                        .components(page_buttons(&prefix, page, pages)),
                ),
            )
            .await?;
    }
    // 時間切れ: ボタンを外す
    handle
        .edit(
            ctx,
            poise::CreateReply::default().embed(page_embed(&places, page, pages)).components(vec![]),
        )
        .await?;
    Ok(())
}

/// 候補地を編集する(登録者・管理者)
#[poise::command(slash_command, guild_only, rename = "編集")]
pub async fn place_edit(
    app: AppContext<'_>,
    #[description = "候補地のID(/場所 一覧 の # の数字)"] id: i64,
) -> Result<(), Error> {
    let ctx = Context::Application(app);
    let Some(row) = db::get_place(&ctx.data().db, id).await? else {
        return reply_ephemeral(ctx, "その候補地は見つかりません。").await;
    };
    if !access::can_modify(ctx, &row.created_by) {
        return reply_ephemeral(ctx, "編集できるのは登録した本人か管理者だけです。").await;
    }

    let defaults = PlaceModal {
        name: row.name.clone(),
        url: row.url.clone(),
        address: row.address.clone(),
        summary: row.summary.clone(),
        note: row.note.clone(),
    };
    let Some(m) = PlaceModal::execute_with_defaults(app, defaults).await? else {
        return Ok(());
    };
    let (name, url, address, summary, note) = (m.name.trim().to_string(), s(&m.url), s(&m.address), s(&m.summary), s(&m.note));
    if let Err(msg) = validate_place(&name, &url, &address, &summary, &note) {
        return reply_ephemeral(ctx, format!("更新できませんでした: {msg}")).await;
    }

    let by = ctx.author().id.get().to_string();
    // 楽観ロック: モーダルを開いた時点のversionと一致する場合だけ更新する
    let ok = db::update_place(&ctx.data().db, id, row.version, &by, &name, &url, &address, &summary, &note).await?;
    if !ok {
        return reply_ephemeral(ctx, "他の人が先に更新または削除したため保存できませんでした。`/場所 一覧` で確認して、もう一度実行してください。").await;
    }
    reply_ephemeral(ctx, "候補地を更新しました。").await?;
    refresh_pinned(ctx).await;
    Ok(())
}

/// 候補地を削除する(登録者・管理者)
#[poise::command(slash_command, guild_only, rename = "削除")]
pub async fn place_delete(
    ctx: Context<'_>,
    #[description = "候補地のID(/場所 一覧 の # の数字)"] id: i64,
) -> Result<(), Error> {
    let Some(row) = db::get_place(&ctx.data().db, id).await? else {
        return reply_ephemeral(ctx, "その候補地は見つかりません。").await;
    };
    if !access::can_modify(ctx, &row.created_by) {
        return reply_ephemeral(ctx, "削除できるのは登録した本人か管理者だけです。").await;
    }
    let by = ctx.author().id.get().to_string();
    // 論理削除(誤削除に対応できるようDBには残す)
    db::delete_place(&ctx.data().db, id, &by).await?;
    reply_ephemeral(ctx, format!("「{}」を削除しました。", row.name)).await?;
    refresh_pinned(ctx).await;
    Ok(())
}
