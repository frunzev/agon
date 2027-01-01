import 'package:agent_orchestration/features/main_window/notices/app_notice_card.dart';
import 'package:agent_orchestration/features/tasks/run_task/run_message_box.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/presentation/run_text.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import '../support/approval_decision_taps.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';
import 'live_task_world.dart';
import 'notifications_ui_world.dart';

const String _answerWait = ' waits for your answer';
const String _approvalWait = ' needs your approval';
const String _personStep = 'Pick version';

String _readTaskTitle(String notification) {
  return notification
      .replaceFirst(_answerWait, '')
      .replaceFirst(_approvalWait, '');
}

Future<void> _leaveApp(
  NotificationsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.notifications.leaveApp();
}

Future<void> _checkLeavesAfterOpening(
  NotificationsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.notifications.openApp();
  await world.tester.pump();
  expect(find.byType(AppNoticeCard), findsOneWidget);

  await world.waitForNoticeTime();
  expect(find.byType(AppNoticeCard), findsNothing);
}

Future<void> _openPairedClient(
  NotificationsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openJobs();
}

Future<void> _stopAppServer(
  NotificationsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.stopAppServer();
}

Future<void> _checkNotified(
  NotificationsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final String text = capitalizeFirstLetter(captures.texts.last);
  expect(world.findNotice(text), findsOneWidget);
}

Future<void> _checkSystemNotification(
  NotificationsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.notifications.shownTexts, <String>[captures.texts.last]);
}

Future<void> _checkNotAsked(
  NotificationsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.notifications.permissionRequestCount, 0);
}

Future<void> _checkAsked(
  NotificationsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.notifications.permissionRequestCount, 1);
}

Future<void> _refusePermission(
  NotificationsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.notifications.refusePermission();
}

Future<void> _openApp(
  NotificationsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.notifications.openApp();
  if (!world.isOpen) {
    await world.openJobs();
  }
  await pumpFrames(world.tester);
}

Future<void> _notifyInBackground(
  NotificationsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final String notification = captures.texts.single;
  final String taskTitle = _readTaskTitle(notification);
  world.notifications.leaveApp();
  await world.openJobs(taskTitle: taskTitle);

  if (notification.endsWith(_answerWait)) {
    await world.reachPersonStep(taskTitle, _personStep);
  } else {
    await world.askForApproval(taskTitle);
  }
  expect(world.notifications.shownTexts, <String>[notification]);
}

Future<void> _askForApprovalToo(
  NotificationsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.askForApproval(captures.texts.single);
}

Future<void> _checkAlsoNotified(
  NotificationsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final List<String> shownTexts = world.notifications.shownTexts;
  expect(shownTexts, hasLength(2));
  expect(shownTexts.last, captures.texts.single);
}

Future<void> _openNotification(
  NotificationsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.notifications.openNotification(world.notifications.shownTexts.single);
  await pumpFrames(world.tester);
}

Future<void> _checkTaskAtStep(
  NotificationsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String taskTitle, String stepName] = captures.texts;
  final RunMessageBox messageBox = world.tester.widget(
    find.byType(RunMessageBox),
  );
  expect(
    world.navigation.currentRoute,
    TaskRunRoute(identifyLiveRun(taskTitle)),
  );
  expect(messageBox.shownStep.name, stepName);
}

Future<void> _checkApprovalShown(
  NotificationsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(
    world.navigation.currentRoute,
    TaskRunRoute(identifyLiveRun(captures.texts.single)),
  );
  expect(find.text('Approve push'), findsOneWidget);
}

Future<void> _notifyBothClients(
  NotificationsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final String notification = captures.texts.last;
  final String taskTitle = _readTaskTitle(notification);
  await world.openJobs(taskTitle: taskTitle);
  world.connectOtherClient();
  await world.askForApproval(taskTitle);

  expect(world.findNotice(taskTitle), findsOneWidget);
  expect(world.otherClientNotifications.shownTexts, <String>[notification]);
}

Future<void> _approveOnThisClient(
  NotificationsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final ApprovalRequest approval = world.live.approvals
      .listPendingApprovals()
      .single;
  world.navigation.openRoute(TaskRunRoute(approval.runId!));
  await pumpFrames(world.tester);
  await tapApprovalDecision(world.tester, ApprovalDecision.approved);
}

Future<void> _checkOtherClientCleared(
  NotificationsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.otherClientNotifications.shownTexts, isEmpty);
}

const List<NotificationsUiStep>
systemNotificationsSteps = <NotificationsUiStep>[
  NotificationsUiStep(
    pattern: 'the app on {string} is in the background',
    handler: _leaveApp,
  ),
  NotificationsUiStep(
    pattern: 'the notice leaves eight seconds after the user opens the app',
    handler: _checkLeavesAfterOpening,
  ),
  NotificationsUiStep(
    pattern: 'the client {string} is paired',
    handler: _openPairedClient,
  ),
  NotificationsUiStep(
    pattern: 'the app server stops answering',
    handler: _stopAppServer,
  ),
  NotificationsUiStep(
    pattern: '{string} is notified {string}',
    handler: _checkNotified,
  ),
  NotificationsUiStep(
    pattern: '{string} shows a system notification {string}',
    handler: _checkSystemNotification,
  ),
  NotificationsUiStep(
    pattern: 'the user was never asked to allow notifications',
    handler: _checkNotAsked,
  ),
  NotificationsUiStep(
    pattern: 'the user refused to allow notifications',
    handler: _refusePermission,
  ),
  NotificationsUiStep(pattern: 'the user opens the app', handler: _openApp),
  NotificationsUiStep(
    pattern: 'the app does not ask to show notifications',
    handler: _checkNotAsked,
  ),
  NotificationsUiStep(
    pattern: 'the app asks to show notifications',
    handler: _checkAsked,
  ),
  NotificationsUiStep(
    pattern: 'the user was notified {string}',
    handler: _notifyInBackground,
  ),
  NotificationsUiStep(
    pattern: 'another step of {string} asks for an approval',
    handler: _askForApprovalToo,
  ),
  NotificationsUiStep(
    pattern: 'the user is also notified {string}',
    handler: _checkAlsoNotified,
  ),
  NotificationsUiStep(
    pattern: 'the user opens the notification',
    handler: _openNotification,
  ),
  NotificationsUiStep(
    pattern: 'the app shows the task {string} at the step {string}',
    handler: _checkTaskAtStep,
  ),
  NotificationsUiStep(
    pattern: 'the app shows the approval of {string}',
    handler: _checkApprovalShown,
  ),
  NotificationsUiStep(
    pattern: '{string} and {string} show {string}',
    handler: _notifyBothClients,
  ),
  NotificationsUiStep(
    pattern: 'the user approves it on {string}',
    handler: _approveOnThisClient,
  ),
  NotificationsUiStep(
    pattern: '{string} no longer shows the notification',
    handler: _checkOtherClientCleared,
  ),
];
