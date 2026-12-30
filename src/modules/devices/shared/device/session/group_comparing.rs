use std::sync::Arc;
use std::time::Duration;

use tokio::task::JoinSet;
use tokio::time::sleep;

use super::device_session::DeviceSession;
use crate::devices::shared::{
    Node, NodeError, SERVERS_NOT_COMPARED, ServerGroupView,
    choose_newer_group, log_link_failure,
};

const COMPARING_PAUSE: Duration = Duration::from_secs(60);

pub async fn keep_comparing_server_groups(node: Arc<Node>) {
    node.settle_server_group().await;
    loop {
        sleep(COMPARING_PAUSE).await;
        node.follow_newer_group().await;
    }
}

impl Node {
    pub async fn settle_server_group(&self) {
        self.first_group_comparison
            .get_or_init(|| self.follow_newer_group())
            .await;
    }

    async fn follow_newer_group(&self) {
        match self.compare_server_groups().await {
            Ok(()) | Err(NodeError::NoAccount | NodeError::NoAppServer) => {}
            Err(problem) => log_link_failure(SERVERS_NOT_COMPARED, &problem),
        }
    }

    async fn compare_server_groups(&self) -> Result<(), NodeError> {
        let session = self.open_session()?;
        if session.server.addresses().len() < 2 {
            return Ok(());
        }
        let answers = ask_every_server(&session).await;

        let _account_update = self.lock_account_updates().await;
        self.require_current_identity(&session)?;
        let record = self.trusted_devices.read()?;
        let saved_group = self.device_files.load_server_group()?;
        let saved_term = saved_group.and_then(|group| group.term);
        let newer_group =
            choose_newer_group(&record, saved_term.as_ref(), answers);
        if let Some(newer_group) = newer_group {
            self.remember_server_group(&newer_group)?;
        }
        Ok(())
    }
}

async fn ask_every_server(session: &DeviceSession) -> Vec<ServerGroupView> {
    let mut asking = JoinSet::new();
    for server in session.server.split_by_server() {
        let identity = Arc::clone(&session.identity);
        asking.spawn(async move {
            server.signed(&identity).probe_server_group().await
        });
    }
    let mut answers = Vec::new();
    while let Some(asked) = asking.join_next().await {
        if let Ok(Ok(view)) = asked {
            answers.push(view);
        }
    }
    answers
}
