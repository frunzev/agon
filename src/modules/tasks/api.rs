mod features;
mod shared;

#[cfg(feature = "server")]
use crate::devices::SharedServer;
#[cfg(feature = "server")]
use crate::workspaces::require_read_keys;
#[cfg(feature = "server")]
use axum::Router;

#[cfg(feature = "device")]
pub use crate::tasks::features::approve_request::{
    APPROVAL_COMMAND_NAMES, describe_approval_action, handle_approval_command,
};
#[cfg(feature = "server")]
pub use crate::tasks::features::approve_request::{
    open_approval as store_new_approval, require_step_holder,
};
#[cfg(feature = "device")]
pub use crate::tasks::features::confirm_work::{
    CONFIRM_COMMAND_NAMES, ConfirmCommand, Fact, describe_facts,
    handle_confirm_command,
};
pub use crate::tasks::features::run_task::choose_runner;
#[cfg(feature = "runner")]
pub use crate::tasks::features::run_task::{
    ADDRESS_PLACEHOLDER, AgentRunExecutor, ApprovalOutcome, AssignmentProblem,
    COMMITTER_NAME, ChangedEntry, CloneSource, CloneSourceProblem,
    ConfigurationProblem, Departure, EntryFacts, EntryRefusal, FolderChanges,
    FolderPair, GivenDecision, HeldStepMessages, KeepAwakeError,
    KeepAwakeGuard, LeftOutChange, NewUserMessages, OPEN_FILE_TOOL,
    OPEN_PAGE_TOOL, OUTCOME_REMINDER, OpenRequest, OperatingSystem,
    OutcomeProblem, PreparedWorkspace, RelayEnding, RelayedOutput,
    RepositoryCheckout, RepositoryWorktreePlan, RunActivity, RunContext,
    RunError, RunExecutor, RunOutcome, RunnerConfiguration, RunnerError,
    RunnerIntervals, RunnerServer, STANDARD_CLONE_TEMPLATE, ServerError,
    SleepPrevention, SlotCounter, SlotError, StepFolders, StepOpening,
    StepPlan, THIS_SYSTEM, TimeLimitReached, TreeEntry, UnfinishedWorkError,
    UpstreamResult, WorkingSteps, WorktreeLifetime, WorktreeOrigin,
    WorktreePlan, WorktreeProblem, WorktreeRequest, apply_repository_patch,
    ask_for_approval, ask_for_outcome, chat_appended, choose_step_opening,
    close_sandboxes, collect_new_user_messages,
    combine_change_commit_subjects, commit_uncommitted_changes,
    compose_assignment_prompt, compose_change_commit_subject,
    compose_open_request, compose_outcome_request, compose_step_prompt,
    count_answered_messages, create_worktrees, describe_earlier_rounds,
    describe_heartbeat, describe_keep_awake_command,
    describe_worktree_request, find_refusal, finish_in_time, is_object_name,
    join_saved_patch, log_login_not_renewed,
    log_machine_claim_removal_failure, log_machine_removal_failure,
    plan_assigned_step, plan_worktree, read_folder_changes, read_patch_text,
    read_reported_outcome, read_repository_patch, read_tree_entries,
    relay_agent_output, remove_forgotten_tasks, remove_task_folder,
    remove_unused_clones, report_step_failure, retell_conversation,
    run_git_as_committer, run_runner, run_runner_loop, send_run_events,
    split_open_requests, start_time_limit, stays_in_project,
    validate_configuration, wait_until_cancelled, write_patch_text,
};
#[cfg(feature = "device")]
pub use crate::tasks::features::run_task::{
    ATTACHED_FILE_COMMAND_NAMES, LIVE_COMMAND_NAMES, LiveWatches,
    RUN_COMMAND_NAMES, RUNNER_COMMAND_NAMES, RunnerSummary,
    describe_runner_summary, handle_attached_file_command,
    handle_live_command, handle_run_command, handle_runner_command,
    summarize_runners,
};
pub use crate::tasks::features::run_task::{
    ATTACHED_FILES_FOLDER, ApprovalLevels, AttachedFile,
    MAXIMUM_ATTACHED_FILE_BYTES, check_attached_file, choose_turn_choice,
    clean_file_name, derive_attached_file_id, describe_placed_file,
    is_connected, read_attached_file, record_link_change, record_step_result,
    resolve_approval_policy, shorten_placed_path, write_attached_file,
};
#[cfg(feature = "server")]
pub use crate::tasks::features::run_task::{
    AttachedFileStorage, LARGEST_RUN, LONGEST_LOG, LONGEST_LOG_LINE,
    drop_oldest_lines, find_agent, fit_log_line, refuse_too_large_run,
};
#[cfg(all(feature = "device", feature = "runner"))]
pub use crate::tasks::features::run_task::{
    ClaimedRuns, FIRST_RETRY_DELAY, LONGEST_RETRY_DELAY, NodeRunnerServer,
    RunnerLauncher, check_signed_work, is_transient_failure,
    keep_watched_events, leave_out_unconfirmed, may_watch_chat,
    next_retry_delay, retry_transient, start_live_host, wait_for_other_link,
};
#[cfg(feature = "server")]
pub use crate::tasks::features::run_task::{
    PresenceWatch, fail_stranded_steps, find_run_project,
    remove_old_attached_files, requeue_abandoned_steps, use_storage,
};
#[cfg(feature = "device")]
pub use crate::tasks::features::run_task::{
    RunnerChoice, RunnerOff, RunnerSettings, RunnerState,
};
#[cfg(feature = "device")]
pub use crate::tasks::features::start_task::{
    TASK_COMMAND_NAMES, TaskSummary, describe_task_summary,
    handle_task_command, queue_task, summarize_tasks,
};
#[cfg(all(feature = "device", feature = "runner"))]
pub use crate::tasks::features::use_terminal::find_task_mounts;
#[cfg(feature = "device")]
pub use crate::tasks::features::use_terminal::{
    LARGEST_TERMINAL_SIDE, LONGEST_TYPED_TEXT, NodeTerminals,
    TERMINAL_COMMAND_NAMES, check_terminal_size, handle_terminal_command,
};
#[cfg(all(feature = "device", feature = "runner"))]
pub use crate::tasks::features::use_terminal::{
    check_terminal_client, check_terminal_peer, serve_terminal,
};
pub use crate::tasks::shared::{
    APPROVAL_DECISION, APPROVALS, AgentQuestion, AnswerPersonStepRequest,
    ApprovalAction, ApprovalDecision, ApprovalRequest,
    ChangeWorkspaceApprovalPolicyRequest, ChatAuthor, ChatMessage,
    ClaimRequest, ClaimResponse, ClockChange, CreateApprovalRequest,
    DecideApprovalRequest, EarlierStepRound, FollowUp, ForgottenWork,
    HeartbeatRequest, LogLine, LoopRounds, MOST_EVENTS_AT_ONCE,
    OpenPersonStep, PERSON_STEPS, RUN, RUN_CANCEL, RUN_EVENTS, RUN_MESSAGES,
    RUN_REPOSITORY_ACCESS, RUN_RETRY, RUN_STEP_ANSWER, RUNNER_ACCEPTING,
    RUNNER_CLAIM, RUNNER_HEARTBEAT, RUNNERS, RUNS, RepositoryAccessRequest,
    RepositoryPatch, Run, RunAssignment, RunEvent, RunEventsRequest,
    RunFailure, RunNote, RunProblem, RunStatus, RunStep, Runner, RunnerTarget,
    SaveTaskRequest, Schedule, ScheduleProblem, SendChatMessageRequest,
    SentMessage, SetAcceptingRunsRequest, SignedDecision, StepInWork,
    StepStatus, TASK, TASK_RUNS, TASKS, Task, TaskDoer, TaskPlace, TaskSaved,
    TaskStart, TaskStatus, TimeOfDay, UNLABELLED_COMMAND_SUMMARY,
    UpdateTaskRequest, WORKSPACE_APPROVAL_POLICY, WORKSPACE_ATTACHED_FILE,
    advance_after_step, advance_newly_done_steps, answer_question,
    apply_step_status, ask_question, create_run, derive_run_status,
    describe_schedule, digest_run_token, fingerprint_request,
    generate_run_token, is_message_for, is_run_finished, is_run_stopped,
    is_step_claimable, is_step_finished, is_step_taken_back,
    list_chat_workspaces, list_slash_commands, mark_messages_read,
    needs_approval, next_run_after, require_changeable_step,
    settle_waiting_steps, sign_decision, skip_unfinished_steps,
    verify_decision, waiting_step,
};
#[cfg(feature = "device")]
pub use crate::tasks::shared::{
    ClientMessage, FileAnswer, FileRequest, RepositoryReference,
    RunnerMessage, TerminalPlace, TerminalRequest, decode_link_message,
    describe_run_progress, encode_link_message, find_latest_run,
    open_chat_message, open_log_line, open_run, open_run_assignment,
    open_task, seal_chat_message, seal_log_line, seal_run_event, seal_task,
};
#[cfg(feature = "runner")]
pub use crate::tasks::shared::{
    HeldWork, TaskBranch, TaskFolder, WorktreeRoots,
    add_kept_branch_worktree_command, add_worktree_command, clone_command,
    fetch_server_commits_command, fetch_task_branch_command, is_folder_of_run,
    list_held_work, list_server_branches_command, move_worktree_command,
    note_task_place, read_task_id, read_task_place,
};
#[cfg(feature = "server")]
pub use crate::tasks::shared::{
    StoppedWork, announce_removed_work, asks_to_sign, drop_signing_requests,
    find_steps_held_by, find_task_workspace, find_work_start,
    has_running_task_in, has_unfinished_run, list_project_tasks,
    refresh_signing_request, remove_projects_with_work,
    remove_work_of_deleted_workspace, stop_work_of, withdraw_earlier_requests,
    withdraw_ended_tokens,
};

#[cfg(feature = "server")]
pub use crate::tasks::features::repeat_as_job::{
    find_due_jobs, run_scheduler, start_due_jobs,
};

#[cfg(feature = "server")]
pub fn answer_requests(server: &SharedServer) -> Router<SharedServer> {
    let requests = features::start_task::answer_requests()
        .merge(features::run_task::answer_requests())
        .merge(features::answer_question::answer_requests())
        .merge(features::approve_request::answer_requests())
        .merge(shared::answer_run_requests());
    require_read_keys(server, requests)
        .merge(features::run_task::answer_policy_requests())
}
