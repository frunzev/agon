import 'package:agent_orchestration/features/tasks/start_task/task_row.dart';
import 'package:agent_orchestration/shared/chat/chat_composer.dart';
import 'package:agent_orchestration/shared/chat/chat_message_views.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/rules/run_lifecycle.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:agent_orchestration/shared/widgets/forms/composer_button.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import '../support/chat_composer_harness.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';
import 'live_task_world.dart';
import 'task_window_page_steps.dart';
import 'task_window_ui_world.dart';
import 'workflows_ui_dependencies.dart';

const String _liveRunnerName = 'office-server';

Future<void> _checkEmptyMessageBox(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openTask('Fix login');
  expect(readComposerInput(world.tester).controller.text, isEmpty);
}

Future<void> _pressStop(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.tester.tap(find.byTooltip(stopAgentLabel));
  await pumpFrames(world.tester);
}

Future<void> _checkRunStopped(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.openedTitle, captures.texts.single);
  expect(world.openedRun.status, RunStatus.cancelled);
}

Future<void> _checkTaskLine(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String line, String title] = captures.texts;
  world.navigation.openSection(const SectionRoute(AppSection.tasks));
  await pumpFrames(world.tester);

  final TaskRow row = world.tester.widget(find.byType(TaskRow));
  expect(row.listed.task.title, title);
  expect(row.line, line);
}

Future<void> _waitForRunner(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.stepStatus = StepStatus.waiting;
}

Future<void> _takeTask(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(captures.texts.first, _liveRunnerName);
  world.stepStatus = StepStatus.waiting;
}

Future<void> _tapInMessageBox(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String label, String title] = captures.texts;
  await world.openTask(title);
  expect(isRunActive(world.openedRun), isTrue);
  await world.tester.tap(
    find.descendant(
      of: find.byType(ChatComposer),
      matching: find.byTooltip(label),
    ),
  );
  await pumpFrames(world.tester);
}

Future<void> _placeWorkingAgent(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String agentName, String title, String runnerName] = captures.texts;
  installRunningWorkflow(
    world,
    title: title,
    agents: <PlacedAgent>[(agentName: agentName, runnerName: runnerName)],
  );
}

Future<void> _checkWorkingNow(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(
    find.descendant(
      of: find.byType(WorkingAgentView),
      matching: find.text(captures.texts.single),
    ),
    findsOneWidget,
  );
}

Future<void> _askToPush(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String title, String branch] = captures.texts;
  final ApprovalRequest approval = buildLiveApproval(title);
  expect((approval.action as PushCommitsAction).branch, branch);
  world.stepStatus = StepStatus.waitingForApproval;
  world.live.approvals.raiseApproval(approval);
}

Future<void> _checkCurrentWait(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(findAnnounced(captures.texts.single), findsOneWidget);
}

const List<TaskWindowUiStep> taskWindowWorkSteps = <TaskWindowUiStep>[
  TaskWindowUiStep(
    pattern: 'the message box is empty',
    handler: _checkEmptyMessageBox,
  ),
  TaskWindowUiStep(
    pattern: 'the user presses stop in the message box',
    handler: _pressStop,
  ),
  TaskWindowUiStep(
    pattern: 'the run of {string} stops',
    handler: _checkRunStopped,
  ),
  TaskWindowUiStep(
    pattern: 'the task list shows {string} for {string}',
    handler: _checkTaskLine,
  ),
  TaskWindowUiStep(
    pattern: 'the task {string} waits for a runner',
    handler: _waitForRunner,
  ),
  TaskWindowUiStep(
    pattern: '{string} took the task {string} and gets ready',
    handler: _takeTask,
  ),
  TaskWindowUiStep(
    pattern: 'the user taps {string} in the message box of {string}',
    handler: _tapInMessageBox,
  ),
  TaskWindowUiStep(
    pattern: 'the task {string} is stopped',
    handler: _checkRunStopped,
  ),
  TaskWindowUiStep(
    pattern: 'the agent {string} of {string} works on the runner {string}',
    handler: _placeWorkingAgent,
  ),
  TaskWindowUiStep(
    pattern: 'the task window shows {string} as working now',
    handler: _checkWorkingNow,
  ),
  TaskWindowUiStep(
    pattern: 'the agent of {string} asks to push to {string}',
    handler: _askToPush,
  ),
  TaskWindowUiStep(
    pattern: 'the task window shows {string} as current',
    handler: _checkCurrentWait,
  ),
];
