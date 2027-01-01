import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/rules/run_lifecycle.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import '../support/fakes.dart';
import '../support/gallery/gallery_runners.dart';
import '../support/gallery/gallery_tasks.dart';
import '../support/run_copies.dart';
import '../support/run_window_harness.dart';
import '../support/runner_memberships.dart';
import '../support/runner_pages.dart';
import '../support/screens/login_failure_checks.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'gherkin/step_pattern.dart';
import 'page_ui_steps.dart';
import 'task_window_ui_world.dart';

final List<StepDefinition<TaskWindowUiWorld>> taskWindowEndSteps =
    <StepDefinition<TaskWindowUiWorld>>[
      ...listPageSteps<TaskWindowUiWorld>(),
      const StepDefinition<TaskWindowUiWorld>(
        pattern: 'the run of {string} failed',
        handler: _checkFailed,
      ),
      const StepDefinition<TaskWindowUiWorld>(
        pattern:
            'the run of {string} failed because Claude Code is not logged in',
        handler: _failWithoutLogin,
      ),
      const StepDefinition<TaskWindowUiWorld>(
        pattern: 'the app opens the page of this computer',
        handler: _checkThisComputerShown,
      ),
      const StepDefinition<TaskWindowUiWorld>(
        pattern: 'an agent works on {string} again',
        handler: _checkWorkedOn,
      ),
      const StepDefinition<TaskWindowUiWorld>(
        pattern: 'the agent of {string} finished without a push',
        handler: _checkFinished,
      ),
      const StepDefinition<TaskWindowUiWorld>(
        pattern: '{string} needs the sandbox and no runner offers it',
        handler: _startWithoutSandbox,
      ),
      const StepDefinition<TaskWindowUiWorld>(
        pattern: 'the task {string} is open in a window of its own',
        handler: _openWindow,
      ),
      const StepDefinition<TaskWindowUiWorld>(
        pattern: 'the window stays on top of other windows',
        handler: _checkOnTop,
      ),
      const StepDefinition<TaskWindowUiWorld>(
        pattern: 'other windows can cover it again',
        handler: _checkNotOnTop,
      ),
    ];

Future<void> _checkFailed(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final Run run = findLatestRun(world, captures.texts.single);
  expect(run.status, RunStatus.failed);
}

Future<void> _failWithoutLogin(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final AppDependencies dependencies = world.app.dependencies;
  final Run failedRun = copyRunWithFailure(
    findLatestRun(world, captures.texts.single),
    const RunFailure(
      stepName: 'Claude Code',
      runner: thisRunnerDeviceId,
      reason: 'Not logged in · Please run /login',
      retryRunsOnSameRunner: false,
    ),
  );
  world.app.replaceDependencies(
    replaceRepositories(
      dependencies,
      taskRepository: FakeTaskRepository(
        tasks: galleryTasks,
        runs: <Run>[failedRun],
        clock: dependencies.clock,
        currentDeviceId: thisRunnerDeviceId,
        workflowRepository:
            dependencies.workflowRepository as FakeWorkflowRepository,
      ),
      runnerRepository: buildGalleryRunnersWithOnline(thisRunnerDeviceId),
    ),
  );
}

Future<void> _checkThisComputerShown(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(
    world.app.navigation.currentRoute,
    const RunnerDetailRoute(thisRunnerDeviceId),
  );
}

Future<void> _checkWorkedOn(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(isRunActive(findLatestRun(world, captures.texts.single)), isTrue);
}

Future<void> _checkFinished(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final Run run = findLatestRun(world, captures.texts.single);
  expect(run.status, RunStatus.done);
}

Future<void> _startWithoutSandbox(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.app.replaceDependencies(
    replaceRepositories(
      world.app.dependencies,
      runnerRepository: buildMemberRunnerRepository(
        runners: <Runner>[
          for (final Runner runner in galleryRunners)
            if (!runner.offers.contains(AgentPlace.container)) runner,
        ],
        offers: null,
        problem: null,
      ),
    ),
  );
  await world.app.dependencies.taskRepository.startTask(
    findNamedTask(world.app.dependencies, captures.texts.single).id,
  );
}

Future<void> _openWindow(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await openOwnWindow(world, findLatestRun(world, captures.texts.single).id);
}

Future<void> _checkOnTop(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.onTopSwitch.isKeptOnTop, isTrue);
}

Future<void> _checkNotOnTop(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.onTopSwitch.isKeptOnTop, isFalse);
}

Run findLatestRun(TaskWindowUiWorld world, String title) {
  final TaskId taskId = findNamedTask(world.app.dependencies, title).id;
  return world.app.dependencies.taskRepository.listRuns(taskId).first;
}

Future<void> openOwnWindow(TaskWindowUiWorld world, RunId runId) async {
  world.navigation = await pumpRunWindow(
    world.tester,
    runId: runId,
    dependencies: world.app.dependencies,
    onTopSwitch: world.onTopSwitch,
  );
}
