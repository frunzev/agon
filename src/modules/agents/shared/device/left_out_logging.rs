use uuid::Uuid;

pub fn log_left_out_item(kind: &str, identifier: Uuid) {
    eprintln!(
        "{kind} {identifier} is left out of the list: its sealed text \
         cannot be opened with any workspace key"
    );
}
