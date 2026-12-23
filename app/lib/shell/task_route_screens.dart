import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/presentation/work_fields.dart';
import 'package:agent_orchestration/screens/approvals/run_approval_prompts.dart';
import 'package:agent_orchestration/screens/task_run/task_run_screen.dart';
import 'package:agent_orchestration/screens/tasks/task_detail_screen.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_section.dart';
import 'package:agent_orchestration/windows/run_window_opener.dart';

Widget buildTaskDetailScreen({
  required TaskId taskId,
  required AppSection section,
  required AppDependencies dependencies,
  required AppNavigation navigation,
}) {
  return TaskDetailScreen(
    taskId: taskId,
    section: section,
    taskRepository: dependencies.taskRepository,
    workFieldWriter: WorkFieldWriter(
      projectRepository: dependencies.projectRepository,
      workflowRepository: dependencies.workflowRepository,
      deviceRepository: dependencies.deviceRepository,
    ),
    navigation: navigation,
  );
}

Widget buildTaskRunScreen({
  required RunId runId,
  required AppDependencies dependencies,
  required AppNavigation navigation,
  required RunWindowOpener? runWindowOpener,
}) {
  return TaskRunScreen(
    runId: runId,
    taskRepository: dependencies.taskRepository,
    workflowRepository: dependencies.workflowRepository,
    projectRepository: dependencies.projectRepository,
    deviceRepository: dependencies.deviceRepository,
    approvalRepository: dependencies.approvalRepository,
    personStepRepository: dependencies.personStepRepository,
    runnerRepository: dependencies.runnerRepository,
    chatRepository: dependencies.chatRepository,
    fileRepository: dependencies.fileRepository,
    requirementReviewRepository: dependencies.requirementReviewRepository,
    clock: dependencies.clock,
    navigation: navigation,
    runWindowOpener: runWindowOpener,
  );
}

Widget buildRunApprovalPrompts({
  required RunId runId,
  required AppDependencies dependencies,
  required Widget child,
}) {
  return RunApprovalPrompts(
    key: ValueKey<RunId>(runId),
    runId: runId,
    taskRepository: dependencies.taskRepository,
    workflowRepository: dependencies.workflowRepository,
    approvalRepository: dependencies.approvalRepository,
    deviceRepository: dependencies.deviceRepository,
    clock: dependencies.clock,
    child: child,
  );
}
