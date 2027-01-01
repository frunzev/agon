#[cfg(feature = "device")]
mod sealed_skill;
#[cfg(feature = "device")]
mod skill_change_view;
#[cfg(feature = "device")]
mod skill_commands;
#[cfg(feature = "device")]
mod skill_proofs;
#[cfg(feature = "device")]
mod skill_routes;
#[cfg(feature = "runner")]
mod skill_selection;

#[cfg(feature = "device")]
pub use sealed_skill::{open_skill, seal_skill, share_skill};
#[cfg(feature = "device")]
pub use skill_change_view::{
    SkillChangeView, describe_skill_change, fingerprint_shown_approval,
};
#[cfg(feature = "device")]
pub use skill_commands::{SKILL_COMMAND_NAMES, handle_skill_command};
#[cfg(feature = "device")]
pub use skill_proofs::{
    INSTRUCTIONS_KIND, find_instructions_proof, has_confirmed_instructions,
    prove_again, sign_skill,
};
#[cfg(feature = "runner")]
pub use skill_selection::select_step_skills;
