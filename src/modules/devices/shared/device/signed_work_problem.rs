use thiserror::Error;

#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum SignedWorkProblem {
    #[error(
        "the {kind} \"{name}\" is not confirmed by one of your devices, so \
         look at it in the app and confirm it"
    )]
    Unconfirmed { kind: &'static str, name: String },
    #[error(
        "the app server sent an older version of the {kind} \"{name}\" than \
         this computer already knows, so nothing was run"
    )]
    Outdated { kind: &'static str, name: String },
    #[error(
        "the app server mixed up parts of different tasks, so nothing was run"
    )]
    MixedUp,
}
