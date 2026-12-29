use orchestration_security::identity::device_id_for;
use orchestration_security::pairing::PairingTranscript;
use orchestration_security::trust_record::TrustRecord;

use crate::node_error::NodeError;

pub fn write_introduction(record: &TrustRecord) -> Result<Vec<u8>, NodeError> {
    Ok(serde_json::to_vec(&record.without_own_keys())?)
}

pub fn read_introduction(
    transcript: &PairingTranscript,
    introduction: &[u8],
    approval_signature: &[u8],
) -> Result<TrustRecord, NodeError> {
    transcript.verify_approval(introduction, approval_signature)?;
    let record: TrustRecord = serde_json::from_slice(introduction)
        .map_err(NodeError::UnreadableAnswer)?;
    let approver_id = device_id_for(&transcript.approver.signing_public_key);
    if !record.is_trusted_client(&approver_id) {
        return Err(NodeError::UnexpectedAnswer(
            "the approving device is not trusted by its own record".to_owned(),
        ));
    }
    Ok(record)
}
