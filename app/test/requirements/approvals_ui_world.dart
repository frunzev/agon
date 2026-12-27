import 'package:agent_orchestration/data/models/approval.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/screens/tasks/task_row.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import '../support/gallery/gallery_identifiers.dart';
import '../support/gallery/gallery_moments.dart';
import 'live_task_world.dart';
import 'main_agent_ui_world.dart';
import 'tasks_ui_world.dart';

final class ApprovalsUiWorld implements PageUiWorld {
  ApprovalsUiWorld({required WidgetTester tester})
    : tasks = TasksUiWorld(tester: tester);

  final TasksUiWorld tasks;
  late ApprovalId _askedApproval;

  WidgetTester get tester => tasks.tester;

  @override
  MainAgentUiWorld get app => tasks.app;

  ApprovalRequest get askedApproval {
    return tasks.live.approvals.findApproval(_askedApproval);
  }

  void askToPush({required String taskTitle, required String branch}) {
    askFor(
      PushCommitsAction(
        repository: 'github.com/acme/app',
        branch: branch,
        commits: const <String>['Fix the login'],
      ),
      taskTitle: taskTitle,
    );
  }

  void askFor(ApprovalAction action, {required String taskTitle}) {
    final Task task = buildLiveTask(
      title: taskTitle,
      status: TaskStatus.waitingForApproval,
    );
    final ApprovalId approvalId = ApprovalId('approval-$taskTitle');
    tasks.tasks.add(task);
    tasks.runs.add(buildLiveRun(task, StepStatus.waitingForApproval));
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
