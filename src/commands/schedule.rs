//! /日程 作成・回答・確定
use super::{refresh_pinned, reply_ephemeral, send_notice};
use crate::{
    access, db,
    error::Error,
    notify::Notice,
    state::Context,
    summary::{fmt_date, Answer},
    validate::parse_date_options,
};
use poise::serenity_prelude as serenity;
use std::{collections::HashSet, time::Duration};

/// 旅行の日程を調整する
#[poise::command(
    slash_command,
    guild_only,
    rename = "日程",
    subcommands("schedule_create", "schedule_answer", "schedule_confirm")
)]
pub async fn schedule(_ctx: Context<'_>) -> Result<(), Error> {
    Ok(())
}

/// 候補日を登録する(管理者・最大25件)
#[poise::command(slash_command, guild_only, rename = "作成", check = "access::admin_check")]
pub async fn schedule_create(
    ctx: Context<'_>,
    #[description = "候補日(YYYY-MM-DD を , か空白で区切る。例: 2027-03-10, 2027-03-11)"] dates: String,
) -> Result<(), Error> {
    ctx.defer_ephemeral().await?;
    if db::confirmed_exists(&ctx.data().db).await? {
        return reply_ephemeral(ctx, "日程は確定済みです。候補日を追加するには先に `/管理 確定取消` を実行してください。").await;
    }
    let existing = db::active_option_count(&ctx.data().db).await?;
    let parsed = match parse_date_options(&dates, existing as usize) {
        Ok(v) => v,
        Err(msg) => return reply_ephemeral(ctx, msg).await,
    };
    let strs: Vec<String> = parsed.iter().map(|d| d.format("%Y-%m-%d").to_string()).collect();
    let by = ctx.author().id.get().to_string();
    let added = db::add_date_options(&ctx.data().db, &strs, &by).await?;
    if added == 0 {
        return reply_ephemeral(ctx, "指定した日付はすべて登録済みです。").await;
    }
    reply_ephemeral(ctx, format!("候補日を{added}件追加しました(現在 {}件)。", existing + added as i64)).await?;
    send_notice(ctx, Notice::DateOptionsAdded { count: added }).await;
    refresh_pinned(ctx).await;
    Ok(())
}

fn select_row(
    custom_id: String,
    placeholder: &str,
    opts: &[(i64, String)],
    selected: &HashSet<i64>,
) -> serenity::CreateActionRow {
    let options = opts
        .iter()
        .map(|(id, date)| {
            serenity::CreateSelectMenuOption::new(fmt_date(date), id.to_string())
                .default_selection(selected.contains(id))
        })
        .collect();
    serenity::CreateActionRow::SelectMenu(
        serenity::CreateSelectMenu::new(custom_id, serenity::CreateSelectMenuKind::String { options })
            .placeholder(placeholder)
            .min_values(0) // 何も選ばない(=すべて×)も許可
            .max_values(opts.len() as u8), // 候補日は最大25件
    )
}

fn answer_components(
    prefix: &str,
    opts: &[(i64, String)],
    yes: &HashSet<i64>,
    maybe: &HashSet<i64>,
) -> Vec<serenity::CreateActionRow> {
    vec![
        select_row(format!("{prefix}:yes"), "○の日を選ぶ", opts, yes),
        select_row(format!("{prefix}:maybe"), "△の日を選ぶ", opts, maybe),
        serenity::CreateActionRow::Buttons(vec![serenity::CreateButton::new(format!("{prefix}:save"))
            .label("確定して保存")
            .style(serenity::ButtonStyle::Success)]),
    ]
}

fn answer_text(opts: &[(i64, String)], yes: &HashSet<i64>, maybe: &HashSet<i64>) -> String {
    let pick = |set: &HashSet<i64>| -> String {
        let v: Vec<String> = opts.iter().filter(|(i, _)| set.contains(i)).map(|(_, d)| fmt_date(d)).collect();
        if v.is_empty() { "なし".into() } else { v.join("、") }
    };
    format!(
        "都合を選んでください。選ばなかった日は×になります。\n**○**: {}\n**△**: {}",
        pick(yes),
        pick(maybe)
    )
}

fn parse_ids(values: &[String]) -> HashSet<i64> {
    values.iter().filter_map(|v| v.parse().ok()).collect()
}

/// 自分の都合を回答する(○の日・△の日。未選択は×)
#[poise::command(slash_command, guild_only, rename = "回答")]
pub async fn schedule_answer(ctx: Context<'_>) -> Result<(), Error> {
    let pool = &ctx.data().db;
    if db::confirmed_exists(pool).await? {
        return reply_ephemeral(ctx, "日程は確定済みです。").await;
    }
    let opts = db::candidate_options(pool).await?;
    if opts.is_empty() {
        return reply_ephemeral(ctx, "候補日がまだありません。管理者の `/日程 作成` を待ってください。").await;
    }

    // 再実行で変更できるよう、保存済みの回答を初期選択にする
    let me = ctx.author().id.get().to_string();
    let saved = db::my_answers(pool, &me).await?;
    let mut yes: HashSet<i64> = opts.iter().map(|(i, _)| *i).filter(|i| saved.get(i) == Some(&Answer::Yes)).collect();
    let mut maybe: HashSet<i64> = opts.iter().map(|(i, _)| *i).filter(|i| saved.get(i) == Some(&Answer::Maybe)).collect();

    let prefix = ctx.id().to_string();
    let handle = ctx
        .send(
            poise::CreateReply::default()
                .content(answer_text(&opts, &yes, &maybe))
                .components(answer_components(&prefix, &opts, &yes, &maybe))
                .ephemeral(true), // 個人の回答はephemeralで本人にのみ表示
        )
        .await?;

    loop {
        let p = prefix.clone();
        let Some(press) = serenity::ComponentInteractionCollector::new(ctx)
            .author_id(ctx.author().id)
            .filter(move |i| i.data.custom_id.starts_with(&p))
            .timeout(Duration::from_secs(600))
            .await
        else {
            // 時間切れ(未保存)
            handle
                .edit(
                    ctx,
                    poise::CreateReply::default()
                        .content("時間切れになりました。もう一度 `/日程 回答` を実行してください(未保存)。")
                        .components(vec![]),
                )
                .await?;
            return Ok(());
        };

        let id = press.data.custom_id.as_str();
        if id.ends_with(":save") {
            let answers: Vec<(i64, Answer)> = opts
                .iter()
                .map(|(i, _)| {
                    let a = if yes.contains(i) {
                        Answer::Yes
                    } else if maybe.contains(i) {
                        Answer::Maybe
                    } else {
                        Answer::No
                    };
                    (*i, a)
                })
                .collect();
            db::save_answers(pool, &me, &answers).await?;
            press
                .create_response(
                    ctx,
                    serenity::CreateInteractionResponse::UpdateMessage(
                        serenity::CreateInteractionResponseMessage::new()
                            .content(format!("保存しました。\n{}\n変更は `/日程 回答` を再実行してください。", answer_text(&opts, &yes, &maybe)))
                            .components(vec![]),
                    ),
                )
                .await?;
            refresh_pinned(ctx).await; // 回答のたびの通知はせず、固定メッセージだけ更新する
            return Ok(());
        }

        // セレクトの更新。後から選んだ側を優先し、○と△が重ならないようにする。
        if let serenity::ComponentInteractionDataKind::StringSelect { values } = &press.data.kind {
            let chosen = parse_ids(values);
            if id.ends_with(":yes") {
                maybe.retain(|i| !chosen.contains(i));
                yes = chosen;
            } else if id.ends_with(":maybe") {
                yes.retain(|i| !chosen.contains(i));
                maybe = chosen;
            }
        }
        press
            .create_response(
                ctx,
                serenity::CreateInteractionResponse::UpdateMessage(
                    serenity::CreateInteractionResponseMessage::new()
                        .content(answer_text(&opts, &yes, &maybe))
                        .components(answer_components(&prefix, &opts, &yes, &maybe)),
                ),
            )
            .await?;
    }
}

/// 旅行日程を確定して通知する(管理者)
#[poise::command(slash_command, guild_only, rename = "確定", check = "access::admin_check")]
pub async fn schedule_confirm(
    ctx: Context<'_>,
    #[description = "確定する日付(YYYY-MM-DD を , か空白で区切る。候補日の中から選ぶ)"] dates: String,
) -> Result<(), Error> {
    ctx.defer_ephemeral().await?;
    let pool = &ctx.data().db;
    if db::confirmed_exists(pool).await? {
        return reply_ephemeral(ctx, "既に確定済みです。やり直すには先に `/管理 確定取消` を実行してください。").await;
    }
    let chosen = match parse_date_options(&dates, 0) {
        Ok(v) => v,
        Err(msg) => return reply_ephemeral(ctx, msg).await,
    };
    let chosen: Vec<String> = chosen.iter().map(|d| d.format("%Y-%m-%d").to_string()).collect();
    let candidates: HashSet<String> = db::candidate_options(pool).await?.into_iter().map(|(_, d)| d).collect();
    let missing: Vec<&String> = chosen.iter().filter(|d| !candidates.contains(*d)).collect();
    if !missing.is_empty() {
        let list = missing.iter().map(|d| d.as_str()).collect::<Vec<_>>().join("、");
        return reply_ephemeral(ctx, format!("候補にない日付が含まれています: {list}")).await;
    }

    let by = ctx.author().id.get().to_string();
    db::confirm_dates(pool, &chosen, &by).await?;
    reply_ephemeral(
        ctx,
        format!("日程を確定しました: {}", chosen.iter().map(|d| fmt_date(d)).collect::<Vec<_>>().join("、")),
    )
    .await?;
    send_notice(ctx, Notice::DateConfirmed { dates: chosen }).await;
    refresh_pinned(ctx).await;
    Ok(())
}
