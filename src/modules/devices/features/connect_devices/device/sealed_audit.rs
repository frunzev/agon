use crate::devices::shared::{AuditEntryView, AuditView};
use crate::workspaces::WorkspaceKeyring;

#[must_use]
pub fn open_audit(keyring: &WorkspaceKeyring, audit: AuditView) -> AuditView {
    let open = |text: String| keyring.open_names_within(&text);
    let open_entry = |entry: AuditEntryView| AuditEntryView {
        event: open(entry.event),
        detail: entry.detail.map(open),
        ..entry
    };
    AuditView {
        entries: audit.entries.into_iter().map(open_entry).collect(),
        left_out: audit.left_out.into_iter().map(open_entry).collect(),
        ..audit
    }
}
