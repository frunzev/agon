use orchestration_api::updates::{AuditEntryView, AuditView};

use super::workspace_keyring::WorkspaceKeyring;

#[must_use]
pub fn open_audit(keyring: &WorkspaceKeyring, audit: AuditView) -> AuditView {
    let open = |text: String| keyring.open_names_within(&text);
    let opened_entries =
        audit.entries.into_iter().map(|entry| AuditEntryView {
            event: open(entry.event),
            detail: entry.detail.map(open),
            ..entry
        });
    AuditView {
        entries: opened_entries.collect(),
        ..audit
    }
}
