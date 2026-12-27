use orchestration_core::approval::ApprovalDecision;

#[derive(Clone, Copy, Debug)]
pub enum ApprovalAnswer {
    Decide(ApprovalDecision),
    NeverDecide,
}

#[derive(Clone, Debug)]
pub enum CancellationRule {
    Never,
    WhenLogContains(String),
    WhenApprovalRequested,
    WhenAskedMoreThan(usize),
}
