import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import '../support/approval_decision_taps.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';
import 'notifications_ui_world.dart';
import 'system_notifications_ui_steps.dart';

Future<void> _notifyBothClients(
  NotificationsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final String notification = captures.texts.last;
  final String taskTitle = readTaskTitle(notification);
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

const List<NotificationsUiStep> twoClientsNotificationSteps =
    <NotificationsUiStep>[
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
