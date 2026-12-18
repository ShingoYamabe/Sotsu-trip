/// コマンド共通のエラー型。詳細はログへ、ユーザーには定型文を返す。
pub type Error = anyhow::Error;

pub const USER_FACING_RETRY: &str = "時間をおいて再実行してください。";
