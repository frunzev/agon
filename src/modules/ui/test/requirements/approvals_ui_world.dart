import 'package:agent_orchestration/features/tasks/start_task/task_row.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import '../support/gallery/gallery_identifiers.dart';
import '../support/gallery/gallery_moments.dart';
import 'live_task_world.dart';
import 'main_agent_ui_world.dart';
import 'sleeping_phone.dart';
import 'tasks_ui_world.dart';

PushCommitsAction buildPushAction(
  String branch, {
  String commit = 'Fix the login',
}) {
  return PushCommitsAction(
    repository: 'github.com/acme/app',
    branch: branch,
    commits: <String>[commit],
  );
}

final class ApprovalsUiWorld implements PageUiWorld {
  ApprovalsUiWorld({required WidgetTester tester})
    : tasks = TasksUiWorld(tester: tester);

  final TasksUiWorld tasks;
  final SleepingPhone phone = SleepingPhone();
  late ApprovalId _askedApproval;

  WidgetTester get tester => tasks.tester;

  @override
  MainAgentUiWorld get app => tasks.app;

  ApprovalRequest get askedApproval {
    return tasks.live.approvals.findApproval(_askedApproval);
  }

  void askToPush({required String taskTitle, required String branch}) {
    askFor(buildPushAction(branch), taskTitle: taskTitle);
  }

  void addAskingTask(String taskTitle) {
    final Task task = buildLiveTask(
      title: taskTitle,
      status: TaskStatus.waitingForApproval,
    );
    tasks.tasks.add(task);
    tasks.runs.add(buildLiveRun(task, StepStatus.waitingForApproval));
  }

  void askFor(ApprovalAction action, {required String taskTitle}) {
    addAskingTask(taskTitle);
    raiseRequest(action, taskTitle: taskTitle);
  }

  void raiseRequest(
    ApprovalAction action, {
    required String taskTitle,
    String prefix = 'approval',
  }) {
    final ApprovalId approvalId = ApprovalId('$prefix-$taskTitle');
    tasks.live.approvals.raiseApproval(
      ApprovalRequest(
        id: approvalId,
        runId: identifyLiveRun(taskTitle),
        action: action,
        requestedBy: GalleryDeviceIds.officeServer,
        requestedAt: galleryNow,
        decision: null,
      ),
    );
    _askedApproval = approvalId;
  }

  void askWhilePhoneSleeps({
    required String taskTitle,
    required String branch,
  }) {
    addAskingTask(taskTitle);
    phone.missPushRequest(taskTitle: taskTitle, branch: branch);
  }

  Finder findInTaskRow(String text) {
    return find.descendant(
      of: find.byType(TaskRow),
      matching: find.text(text),
    );
  }

  Future<void> tapInTaskRow(String button) async {
    await tester.tap(findInTaskRow(button));
    await pumpFrames(tester);
  }
}
