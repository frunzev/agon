import 'package:agent_orchestration/features/main_window/menu/side_rail.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import '../support/command_stories.dart';
import 'approvals_told_command_ui_steps.dart';
import 'approvals_ui_steps.dart';
import 'approvals_ui_world.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';
import 'live_task_world.dart';

const List<ApprovalsUiStep> approvalsEndedWorkSteps = <ApprovalsUiStep>[
  ApprovalsUiStep(
    pattern: 'the chat of {string} is open and its agent asks to run {string}',
    handler: _openAskingChat,
  ),
  ApprovalsUiStep(
    pattern: 'the work of {string} is stopped',
    handler: _stopWork,
  ),
  ApprovalsUiStep(
    pattern: 'the menu counts no waiting approval',
    handler: _checkNothingCounted,
  ),
];

Future<void> _openAskingChat(
  ApprovalsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String taskTitle, String command] = captures.texts;
  addToldRun(
    world,
    tellWaitingCommand(taskTitle: taskTitle, command: command),
  );
  await world.tasks.openChat(taskTitle);
}

Future<void> _stopWork(
  ApprovalsUiWorld world,
  StepCaptures captures,
  DataTable table,
) => stopWork(world, captures.texts.single);

Future<void> _checkNothingCounted(
  ApprovalsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(readWaitingCount(world.tester), 0);
}

Future<void> stopWork(ApprovalsUiWorld world, String taskTitle) async {
  final LiveTasks live = world.tasks.live;
  final RunId runId = identifyLiveRun(taskTitle);
  await live.taskRepository.cancelRun(runId);
  live.approvals.withdrawRequestsOf(runId);
  await pumpFrames(world.tester);
}

int readWaitingCount(WidgetTester tester) {
  return tester.widget<SideRail>(find.byType(SideRail)).pendingApprovalCount;
}
