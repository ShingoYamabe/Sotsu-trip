//! 現状まとめの集計ロジック(DB・Discordに依存しない純粋なデータ構造)。
use chrono::{Datelike, NaiveDate, Weekday};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    Yes,   // ○
    Maybe, // △
    No,    // ×(未選択も×)
}

impl Answer {
    pub fn symbol(self) -> &'static str {
        match self {
            Answer::Yes => "○",
            Answer::Maybe => "△",
            Answer::No => "×",
        }
    }

    /// DB保存用の値('o' / 'tri' / 'x')。
    pub fn as_db(self) -> &'static str {
        match self {
            Answer::Yes => "o",
            Answer::Maybe => "tri",
            Answer::No => "x",
        }
    }

    pub fn from_db(s: &str) -> Answer {
        match s {
            "o" => Answer::Yes,
            "tri" => Answer::Maybe,
            _ => Answer::No,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Tally {
    pub yes: u32,
    pub maybe: u32,
    pub no: u32,
}

#[derive(Debug, Clone)]
pub struct ParticipantRow {
    pub display_name: String, // 画像・Embedには表示名のみ(IDは載せない)
    pub cells: Vec<Answer>,   // dates と同じ並び
}

#[derive(Debug, Clone, Default)]
pub struct PlaceSummary {
    pub name: String,
    pub created_by_name: String,
}

#[derive(Debug, Clone, Default)]
pub struct Snapshot {
    pub dates: Vec<String>, // 表示用の日付(YYYY-MM-DD)
    pub rows: Vec<ParticipantRow>,
    pub tallies: Vec<Tally>, // dates と同じ並び
    pub places: Vec<PlaceSummary>,
    pub decided: Vec<(String, String)>, // 決定事項(キー, 値)
    pub undecided: Vec<String>,         // 未決定事項の説明
}

/// 参加者×候補日のマトリクスと日ごとの集計を作る。未回答は×として扱う。
pub fn build_matrix(
    participants: &[(String, String)],                 // (discord_id, display_name)
    options: &[(i64, String)],                         // (option_id, date)
    answers: &[(String, i64, Answer)],                 // (discord_id, option_id, answer)
) -> (Vec<ParticipantRow>, Vec<Tally>) {
    let map: HashMap<(&str, i64), Answer> = answers
        .iter()
        .map(|(u, o, a)| ((u.as_str(), *o), *a))
        .collect();

    let mut tallies = vec![Tally::default(); options.len()];
    let mut rows = Vec::with_capacity(participants.len());
    for (id, name) in participants {
        let mut cells = Vec::with_capacity(options.len());
        for (i, (opt_id, _)) in options.iter().enumerate() {
            let a = map.get(&(id.as_str(), *opt_id)).copied().unwrap_or(Answer::No);
            match a {
                Answer::Yes => tallies[i].yes += 1,
                Answer::Maybe => tallies[i].maybe += 1,
                Answer::No => tallies[i].no += 1,
            }
            cells.push(a);
        }
        rows.push(ParticipantRow { display_name: name.clone(), cells });
    }
    (rows, tallies)
}

fn weekday_ja(w: Weekday) -> &'static str {
    match w {
        Weekday::Mon => "月",
        Weekday::Tue => "火",
        Weekday::Wed => "水",
        Weekday::Thu => "木",
        Weekday::Fri => "金",
        Weekday::Sat => "土",
        Weekday::Sun => "日",
    }
}

/// "2027-03-10" → "3/10(水)"。解釈できなければそのまま返す。
pub fn fmt_date(s: &str) -> String {
    match NaiveDate::parse_from_str(s, "%Y-%m-%d") {
        Ok(d) => format!("{}/{}({})", d.month(), d.day(), weekday_ja(d.weekday())),
        Err(_) => s.to_string(),
    }
}

impl Snapshot {
    pub fn undecided_text(&self) -> String {
        if self.undecided.is_empty() {
            "なし".to_string()
        } else {
            self.undecided.iter().map(|u| format!("・{u}")).collect::<Vec<_>>().join("\n")
        }
    }

    /// 画像生成に失敗したときの代替表示(表示名のみ。IDは載せない)。
    pub fn as_text(&self) -> String {
        let mut s = String::new();
        s.push_str("**参加者×候補日**\n");
        if self.dates.is_empty() {
            s.push_str("(候補日はまだありません)\n");
        } else {
            s.push_str(&format!(
                "日付: {}\n",
                self.dates.iter().map(|d| fmt_date(d)).collect::<Vec<_>>().join(" / ")
            ));
            for r in &self.rows {
                let cells: String = r.cells.iter().map(|a| a.symbol()).collect::<Vec<_>>().join(" ");
                s.push_str(&format!("{}: {}\n", r.display_name, cells));
            }
            s.push_str(&format!(
                "集計(○/△): {}\n",
                self.tallies.iter().map(|t| format!("{}/{}", t.yes, t.maybe)).collect::<Vec<_>>().join(" ")
            ));
        }
        s.push_str(&format!("\n**候補地({}件)**\n", self.places.len()));
        for p in &self.places {
            s.push_str(&format!("・{}({})\n", p.name, p.created_by_name));
        }
        s.push_str("\n**決定事項**\n");
        if self.decided.is_empty() {
            s.push_str("なし\n");
        }
        for (k, v) in &self.decided {
            s.push_str(&format!("・{k}: {v}\n"));
        }
        s
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn fmt_date_ja() {
        assert_eq!(super::fmt_date("2027-03-10"), "3/10(水)");
        assert_eq!(super::fmt_date("bad"), "bad");
    }

    use super::*;

    #[test]
    fn unanswered_counts_as_no() {
        let participants = vec![("1".into(), "A".into()), ("2".into(), "B".into())];
        let options = vec![(10, "2027-03-10".into()), (11, "2027-03-11".into())];
        let answers = vec![
            ("1".into(), 10, Answer::Yes),
            ("1".into(), 11, Answer::Maybe),
            ("2".into(), 10, Answer::Yes),
        ];
        let (rows, t) = build_matrix(&participants, &options, &answers);
        assert_eq!(rows[1].cells, vec![Answer::Yes, Answer::No]);
        assert_eq!(t[0], Tally { yes: 2, maybe: 0, no: 0 });
        assert_eq!(t[1], Tally { yes: 0, maybe: 1, no: 1 });
    }
}
