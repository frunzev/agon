use crate::workspaces::shared::{AccountUpdates, DeviceProblem};

pub async fn ask_with_current_keys<Desk, Answer, Asking>(
    desk: &Desk,
    ask: impl Fn(Desk::Session) -> Asking,
) -> Result<Answer, DeviceProblem>
where
    Desk: AccountUpdates,
    Asking: Future<Output = Result<Answer, DeviceProblem>>,
{
    match ask(desk.open_session()?).await {
        Err(problem) if problem.needs_current_keys() => {
            desk.refresh_account(&desk.open_session()?).await?;
            ask(desk.open_session()?).await
        }
        outcome => outcome,
    }
}
