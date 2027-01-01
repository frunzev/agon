import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/widgets/app_dialog.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import 'approvals_ui_world.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'gherkin/step_pattern.dart';

const Duration _betweenQuickTaps = Duration(milliseconds: 150);

typedef ApprovalsUiStep = StepDefinition<ApprovalsUiWorld>;

const List<ApprovalsUiStep> approvalsSteps = <ApprovalsUiStep>[
  ApprovalsUiStep(
    pattern: 'the agent of {string} asks to push to {string}',
    handler: _askToPush,
  ),
  ApprovalsUiStep(pattern: 'the user opens the app', handler: _openApp),
  ApprovalsUiStep(pattern: 'the app shows {string}', handler: _checkShown),
  ApprovalsUiStep(
    pattern: 'it offers {string} and {string}',
    handler: _checkOffered,
  ),
  ApprovalsUiStep(pattern: 'the user taps {string}', handler: _tapOnce),
  ApprovalsUiStep(
    pattern: 'it also asks to push to {string}',
    handler: _askToPushAgain,
  ),
  ApprovalsUiStep(
    pattern: 'the user quickly taps {string} twice',
    handler: _tapTwice,
  ),
  ApprovalsUiStep(
    pattern: 'only one of the two pushes is approved',
    handler: _checkOneDecided,
  ),
  ApprovalsUiStep(pattern: 'the approval is decided', handler: _checkDecided),
  ApprovalsUiStep(
    pattern: 'the user was not asked for a password or fingerprint',
    handler: _checkNothingAsked,
  ),
];

Future<void> _askToPush(
  ApprovalsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String taskTitle, String branch] = captures.texts;
  world.askToPush(taskTitle: taskTitle, branch: branch);
}

Future<void> _openApp(
  ApprovalsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.tasks.openTasks();
}

Future<void> _checkShown(
  ApprovalsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.findInTaskRow(captures.texts.single), findsOneWidget);
}

Future<void> _checkOffered(
  ApprovalsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  for (final String button in captures.texts) {
    expect(world.findInTaskRow(button), findsOneWidget, reason: button);
  }
}

Future<void> _tapOnce(
  ApprovalsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.tasks.openTasks();
  expect(world.askedApproval.isPending, isTrue);
  await world.tapInTaskRow(captures.texts.single);
}

Future<void> _askToPushAgain(
  ApprovalsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.raiseRequest(
    buildPushAction(captures.texts.single),
    taskTitle: world.tasks.tasks.single.title,
    prefix: 'second',
  );
}

Future<void> _tapTwice(
  ApprovalsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.tasks.openTasks();
  final Offset place = world.tester.getCenter(
    world.findInTaskRow(captures.texts.single),
  );
  await world.tester.tapAt(place);
  await world.tester.pump(_betweenQuickTaps);
  await world.tester.tapAt(place);
  await pumpFrames(world.tester);
}

Future<void> _checkOneDecided(
  ApprovalsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final Iterable<bool> decided = world.tasks.live.approvals
      .listApprovals()
      .map((ApprovalRequest request) => !request.isPending);
  expect(decided, unorderedEquals(<bool>[true, false]));
}

Future<void> _checkDecided(
  ApprovalsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.askedApproval.isPending, isFalse);
}

bool _hidesTypedText(Widget widget) {
  return widget is EditableText && widget.obscureText;
}

Future<void> _checkNothingAsked(
  ApprovalsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(find.byType(AppDialog), findsNothing);
  expect(find.byWidgetPredicate(_hidesTypedText), findsNothing);
}
