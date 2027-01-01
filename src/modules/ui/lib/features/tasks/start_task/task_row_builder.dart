import 'dart:async';

import 'package:agent_orchestration/features/tasks/approve_request/api.dart';
import 'package:agent_orchestration/features/tasks/start_task/decision_pause.dart';
import 'package:agent_orchestration/features/tasks/start_task/task_agent.dart';
import 'package:agent_orchestration/features/tasks/start_task/task_line_text.dart';
import 'package:agent_orchestration/features/tasks/start_task/task_page.dart';
import 'package:agent_orchestration/features/tasks/start_task/task_row.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/agent_choice.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/data/rules/task_groups.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/parts/action_refusal.dart';
import 'package:agent_orchestration/shared/presentation/device_names.dart';
import 'package:agent_orchestration/shared/presentation/project_names.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:flutter/widgets.dart';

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
      return AppButton.primary(
        label: answerLabel,
        onPressed: () => _openTask(listed.task),
      );
    }
    final ApprovalRequest? approval = listed.approval;
    if (approval != null) {
      return _buildDecisionButtons(context, approval);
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

  Widget _buildDecisionButtons(
    BuildContext context,
    ApprovalRequest approval,
  ) {
    void decideOnce(ApprovalDecision decision) {
      if (DecisionPause.mayDecide(context)) {
        unawaited(_decide(context, approval, decision));
      }
    }

    return Wrap(
      alignment: WrapAlignment.end,
      spacing: AppSpacing.space2,
      runSpacing: AppSpacing.space2,
      children: <Widget>[
        AppButton.secondary(
          label: denyDecisionLabel,
          onPressed: () => decideOnce(ApprovalDecision.denied),
        ),
        AppButton.primary(
          label: approveTaskLabel,
          onPressed: () => decideOnce(ApprovalDecision.approved),
        ),
      ],
    );
  }

  void _openTask(Task task) {
    navigation.openRoute(
      findTaskPage(task: task, taskRepository: dependencies.taskRepository),
    );
  }

  Future<void> _decide(
    BuildContext context,
    ApprovalRequest approval,
    ApprovalDecision decision,
  ) {
    return ApprovalReview(
      approvalRepository: dependencies.approvalRepository,
      workflowRepository: dependencies.workflowRepository,
      deviceRepository: dependencies.deviceRepository,
      clock: dependencies.clock,
    ).decide(
      rootContext: Navigator.of(context, rootNavigator: true).context,
      request: approval,
      decision: decision,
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
