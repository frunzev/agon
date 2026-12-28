use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use orchestration_core::device::SandboxKind;
use orchestration_core::identifiers::DeviceId;
use orchestration_runner::runner::remove_left_containers;
use orchestration_runner::runner_configuration::RunnerConfiguration;
use tokio::runtime::Handle;
use tokio::time::timeout;

use super::agent_placing::find_settings_place;
use super::credential_passing::choose_container_credential;
use super::host_detection::{detect_runner_settings, read_host_facts};
use super::image_check::probe_local_image;
use super::node_runner_server::NodeRunnerServer;
use super::offer_checks::check_offers;
use super::prepared_runner::PreparedRunner;
use super::runner_handle::{RunnerHandle, RunnerTurn};
use crate::agent_credentials::AgentCredential;
use crate::device_roles::can_run_tasks;
use crate::node::Node;
use crate::node_configuration::NodeConfiguration;
use crate::node_error::NodeError;
use crate::place_offers::PlaceOffer;
use crate::runner_settings::{RunnerChoice, SandboxSettings};
use crate::runner_state::RunnerState;

const IMAGE_RECHECK_INTERVAL: Duration = Duration::from_secs(10);
const CONTAINER_REMOVAL_LIMIT: Duration = Duration::from_secs(10);
const RUNNER_END_LIMIT: Duration = Duration::from_secs(3);

#[derive(Debug, PartialEq, Eq)]
struct RunnerPlan {
    device_id: DeviceId,
    sandboxes: Vec<SandboxSettings>,
    container_credential: Option<AgentCredential>,
}

#[derive(Debug)]
struct RunningRunner {
    plan: RunnerPlan,
    handle: RunnerHandle,
}

type RunnerSlot = Option<RunningRunner>;

#[derive(Debug)]
pub(crate) struct RunnerLauncher {
    prepared: Option<PreparedRunner>,
    running_runner: Mutex<RunnerSlot>,
    runner_turn: RunnerTurn,
    open_engine_question: tokio::sync::Mutex<()>,
    last_image_check: Mutex<Option<Instant>>,
    container_configuration: Mutex<Option<RunnerConfiguration>>,
}

impl RunnerLauncher {
    pub(crate) fn prepare(
        configuration: &NodeConfiguration,
    ) -> Result<Self, NodeError> {
        let starting_settings = match &configuration.runner {
            Some(RunnerChoice::Off(_)) => None,
            Some(RunnerChoice::Given(settings)) => Some(settings.clone()),
            None => Some(detect_runner_settings(&read_host_facts())),
        };
        let claim_interval =
            Duration::from_secs(configuration.runner_claim_seconds);
        let prepared = match starting_settings {
            Some(settings) => Some(PreparedRunner::prepare(
                settings,
                &configuration.data_directory,
                claim_interval,
            )?),
            None => None,
        };
        Ok(Self {
            prepared,
            running_runner: Mutex::new(None),
            runner_turn: RunnerTurn::default(),
            open_engine_question: tokio::sync::Mutex::new(()),
            last_image_check: Mutex::new(None),
            container_configuration: Mutex::new(None),
        })
    }

    pub(crate) fn start_when_ready(
        &self,
        runtime: &Handle,
        node: &Arc<Node>,
    ) -> Result<(), NodeError> {
        let Some(prepared) = &self.prepared else {
            return Ok(());
        };
        let runner_state = node.runner_state();
        while let Some(wanted) = plan_runner(prepared, node)? {
            runner_state.record_settings(prepared.starting_settings.clone());
            if !self.is_image_check_due(runner_state, &wanted) {
                return Ok(());
            }
            let Ok(_question) = self.open_engine_question.try_lock() else {
                return Ok(());
            };
            let checked_offers =
                check_offers(&wanted.sandboxes, probe_local_image);

            let mut running_runner = self.lock_runner();
            let latest = plan_runner(prepared, node)?;
            if latest.as_ref() != Some(&wanted) {
                continue;
            }

            let working_sandboxes =
                keep_working(&wanted.sandboxes, &checked_offers);
            runner_state.record_checked_offers(checked_offers);
            *self.lock_last_image_check() = Some(Instant::now());
            let working = RunnerPlan {
                sandboxes: working_sandboxes,
                ..wanted
            };
            let runner_slot = &mut running_runner;
            self.run_plan(runtime, node, prepared, working, runner_slot)?;
        }
        self.end_runner();
        runner_state.forget_settings();
        Ok(())
    }

    fn run_plan(
        &self,
        runtime: &Handle,
        node: &Arc<Node>,
        prepared: &PreparedRunner,
        plan: RunnerPlan,
        running_runner: &mut RunnerSlot,
    ) -> Result<(), NodeError> {
        if is_running(running_runner.as_ref(), &plan) {
            return Ok(());
        }
        if let Some(previous) = running_runner.take() {
            previous.handle.end();
        }
        if plan.sandboxes.is_empty() {
            return Ok(());
        }

        let configuration = prepared.configure_for_device(
            &plan.sandboxes,
            plan.container_credential.as_ref(),
            plan.device_id.clone(),
        );
        self.remember_containers(&configuration);
        let endpoint = node.peer_side()?.link_point().endpoint();
        let server = NodeRunnerServer::new(Arc::clone(node));
        let runner_turn = Arc::clone(&self.runner_turn);
        let handle = RunnerHandle::start(
            runtime,
            endpoint,
            server,
            configuration,
            runner_turn,
        );
        *running_runner = Some(RunningRunner { plan, handle });
        Ok(())
    }

    pub(crate) fn stop(&self, runtime: &Handle) {
        self.end_runner();
        let bounded_wait =
            async { timeout(RUNNER_END_LIMIT, self.runner_turn.lock()).await };
        let _runner_end = runtime.block_on(bounded_wait);
    }

    fn end_runner(&self) {
        let running_runner = self.lock_runner().take();
        if let Some(running) = running_runner {
            running.handle.end();
        }
    }

    pub(crate) fn remove_left_containers(&self) {
        let configuration = self.lock_container_configuration().take();
        if let Some(configuration) = configuration {
            remove_left_containers(configuration, CONTAINER_REMOVAL_LIMIT);
        }
    }

    fn remember_containers(&self, configuration: &RunnerConfiguration) {
        let runs_containers = configuration
            .sandboxes
            .iter()
            .any(|sandbox| sandbox.kind == SandboxKind::Container);
        if runs_containers {
            *self.lock_container_configuration() = Some(configuration.clone());
        }
    }

    fn is_image_check_due(
        &self,
        runner_state: &RunnerState,
        wanted: &RunnerPlan,
    ) -> bool {
        let running_runner = self.lock_runner();
        let running = running_runner.as_ref();
        let has_new_credential = running.is_some_and(|running| {
            running.plan.container_credential != wanted.container_credential
        });
        let has_new_offers =
            have_offers_changed(runner_state, &wanted.sandboxes);
        if has_new_credential || has_new_offers {
            return true;
        }

        let last_check = *self.lock_last_image_check();
        let is_last_check_old = last_check.is_none_or(|checked_at| {
            checked_at.elapsed() >= IMAGE_RECHECK_INTERVAL
        });
        is_last_check_old && !is_running(running, wanted)
    }

    fn lock_last_image_check(&self) -> MutexGuard<'_, Option<Instant>> {
        self.last_image_check
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn lock_container_configuration(
        &self,
    ) -> MutexGuard<'_, Option<RunnerConfiguration>> {
        self.container_configuration
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn lock_runner(&self) -> MutexGuard<'_, RunnerSlot> {
        self.running_runner
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}

fn plan_runner(
    prepared: &PreparedRunner,
    node: &Node,
) -> Result<Option<RunnerPlan>, NodeError> {
    let saved_account = node.device_files().load_account()?;
    let runner_account =
        saved_account.filter(|account| can_run_tasks(account.device.role));
    let Some(account) = runner_account else {
        return Ok(None);
    };

    let sandboxes = prepared.choose_offered_sandboxes(node.runner_state());
    let container_credential = choose_container_credential(
        &sandboxes,
        node.agent_credentials().current(),
    );
    Ok(Some(RunnerPlan {
        device_id: account.device.id,
        sandboxes,
        container_credential,
    }))
}

fn keep_working(
    offered: &[SandboxSettings],
    checked_offers: &[PlaceOffer],
) -> Vec<SandboxSettings> {
    let mut working_sandboxes = Vec::new();
    for (sandbox, checked_offer) in offered.iter().zip(checked_offers) {
        if checked_offer.problem.is_none() {
            working_sandboxes.push(sandbox.clone());
        }
    }
    working_sandboxes
}

fn have_offers_changed(
    runner_state: &RunnerState,
    offered: &[SandboxSettings],
) -> bool {
    let mut checked_places = Vec::new();
    for checked_offer in runner_state.checked_offers() {
        checked_places.push(checked_offer.place);
    }
    let mut offered_places = Vec::new();
    for sandbox in offered {
        offered_places.push(find_settings_place(sandbox));
    }
    checked_places != offered_places
}

fn is_running(running: Option<&RunningRunner>, plan: &RunnerPlan) -> bool {
    running.is_some_and(|running| running.plan == *plan)
}
