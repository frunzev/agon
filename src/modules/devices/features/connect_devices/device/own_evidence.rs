use crate::devices::shared::{AuditView, HostedAppServer, Node, NodeError};

pub fn add_own_evidence(
    node: &Node,
    mut audit: AuditView,
) -> Result<AuditView, NodeError> {
    let kept_server = node
        .lock_hosted_app_server()
        .as_ref()
        .map(HostedAppServer::server);
    let Some(server) = kept_server else {
        return Ok(audit);
    };
    for entry in server.list_left_out_entries()? {
        let mut shown = audit.entries.iter().chain(&audit.left_out);
        if shown.all(|known| known.hash != entry.hash) {
            audit.left_out.push(entry);
        }
    }
    Ok(audit)
}
