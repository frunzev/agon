use super::local_logins::ask_in_time;
use super::login_logging::log_unsettled_login;
use super::subscription_folders::SubscriptionFolders;

pub(crate) async fn settle_left_logins(folders: &SubscriptionFolders) {
    let left_logins = folders.list_unfinished().unwrap_or_else(|problem| {
        log_unsettled_login(&problem.into());
        Vec::new()
    });
    for subscription in left_logins {
        let environment = folders.build_environment(subscription);
        let state = ask_in_time(subscription.agent, environment).await;
        if let Err(problem) = folders.settle_left_login(subscription, state) {
            log_unsettled_login(&problem.into());
        }
    }
}
