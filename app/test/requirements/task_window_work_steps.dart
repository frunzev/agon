import 'package:agent_orchestration/data/models/approval.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/screens/chat/chat_message_views.dart';
import 'package:agent_orchestration/widgets/forms/composer_button.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import '../support/chat_composer_harness.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';
import 'live_task_world.dart';
import 'task_window_page_steps.dart';
import 'task_window_ui_world.dart';
import 'workflows_ui_dependencies.dart';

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
