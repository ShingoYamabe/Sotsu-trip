//! 現状まとめの集計ロジック(DB・Discordに依存しない純粋なデータ構造)。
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

#[cfg(test)]
mod tests {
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
