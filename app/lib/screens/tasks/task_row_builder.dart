import 'dart:async';

import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/models/agent_choice.dart';
import 'package:agent_orchestration/data/models/approval.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/data/rules/task_groups.dart';
import 'package:agent_orchestration/presentation/device_names.dart';
import 'package:agent_orchestration/presentation/project_names.dart';
import 'package:agent_orchestration/screens/approvals/approval_review.dart';
import 'package:agent_orchestration/screens/shared/action_refusal.dart';
import 'package:agent_orchestration/screens/tasks/task_agent.dart';
import 'package:agent_orchestration/screens/tasks/task_line_text.dart';
import 'package:agent_orchestration/screens/tasks/task_page.dart';
import 'package:agent_orchestration/screens/tasks/task_row.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/widgets/app_button.dart';

const String approveTaskLabel = 'Approve';
const String answerLabel = 'Answer';
const String tryTaskAgainLabel = 'Try again';

final class TaskRowBuilder {
  const TaskRowBuilder({required this.dependencies, required this.navigation});

  final AppDependencies dependencies;
  final AppNavigation navigation;

  Widget build(BuildContext context, ListedTask listed) {
    final List<Workflow> workflows = dependencies.workflowRepository
        .listWorkflows();
    final AgentChoice? agent = findTaskAgent(
      listed: listed,
      workflows: workflows,
    );

    return TaskRow(
      key: ValueKey<TaskId>(listed.task.id),
      listed: listed,
      line: describeTaskLine(
        listed: listed,
        workflows: workflows,
        deviceNames: DeviceNames(dependencies.deviceRepository.listDevices()),
      ),
      agent: agent == null
          ? null
          : TaskAgentLabel(
              choice: agent,
              catalog: dependencies.agentCatalogRepository.catalog,
            ),
      projectName: describeProjectName(
        projectRepository: dependencies.projectRepository,
        projectId: listed.task.projectId,
      ),
      end: _buildEnd(context, listed),
      onOpened: () => _openTask(listed.task),
    );
  }

  Widget _buildEnd(BuildContext context, ListedTask listed) {
    if (listed.question != null) {
      return AppButton.secondary(
        label: answerLabel,
        onPressed: () => _openTask(listed.task),
      );
    }
    final ApprovalRequest? approval = listed.approval;
    if (approval != null) {
      return AppButton.primary(
        label: approveTaskLabel,
        onPressed: () => unawaited(_approve(context, approval)),
      );
    }
    final Run? run = listed.latestRun;
    if (run != null && listed.task.status == TaskStatus.failed) {
      return AppButton.secondary(
        label: tryTaskAgainLabel,
        onPressed: () => unawaited(_tryAgain(context, listed.task, run)),
      );
    }
    return Text(describeTaskAge(listed, dependencies.clock.now()));
  }

  void _openTask(Task task) {
    navigation.openRoute(
      findTaskPage(task: task, taskRepository: dependencies.taskRepository),
    );
  }

  Future<void> _approve(BuildContext context, ApprovalRequest approval) {
    return ApprovalReview(
      approvalRepository: dependencies.approvalRepository,
      workflowRepository: dependencies.workflowRepository,
      deviceRepository: dependencies.deviceRepository,
      clock: dependencies.clock,
    ).decide(
      rootContext: Navigator.of(context, rootNavigator: true).context,
      request: approval,
      decision: ApprovalDecision.approved,
    );
  }

  Future<void> _tryAgain(BuildContext context, Task task, Run run) {
    return runShowingRefusal(
      context: context,
      title: task.title,
      actionLabel: tryTaskAgainLabel,
      action: () => dependencies.taskRepository.retryRun(run.id),
    );
  }
}
