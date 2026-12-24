import 'dart:async';

import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/models/agent_catalog.dart';
import 'package:agent_orchestration/data/models/agent_choice.dart';
import 'package:agent_orchestration/data/models/approval.dart';
import 'package:agent_orchestration/data/models/project.dart';
import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/data/rules/offered_choice.dart';
import 'package:agent_orchestration/presentation/agent_place_text.dart';
import 'package:agent_orchestration/presentation/approval_policy_text.dart';
import 'package:agent_orchestration/presentation/doer_text.dart';
import 'package:agent_orchestration/screens/chat/agent_field_selects.dart';
import 'package:agent_orchestration/screens/chat/message_box_selects.dart';
import 'package:agent_orchestration/screens/chat/runner_select.dart';
import 'package:agent_orchestration/screens/shared/action_refusal.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/theme/layout_size.dart';
import 'package:agent_orchestration/widgets/forms/form_field_block.dart';
import 'package:agent_orchestration/widgets/forms/select_entry.dart';
import 'package:agent_orchestration/widgets/forms/select_field.dart';

class TaskSettings extends StatelessWidget {
  const TaskSettings({
    required this.task,
    required this.dependencies,
    super.key,
  });

  final Task task;
  final AppDependencies dependencies;

  @override
  Widget build(BuildContext context) {
    final TaskDoer doer = task.doer;
    final List<Widget> fields = <Widget>[
      if (doer is OneAgentDoer) ..._buildAgentFields(context, doer),
      if (doer is WorkflowDoer) _buildWorkflowField(),
      FormFieldBlock(
        label: 'Where',
        children: <Widget>[_buildPlaceSelect(context)],
      ),
      FormFieldBlock(
        label: approvalPolicyLabel,
        children: <Widget>[_buildApprovalSelect(context)],
      ),
    ];

    if (LayoutSize.of(context).isCompact) {
      return Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        spacing: AppSpacing.space4,
        children: fields,
      );
    }
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      spacing: AppSpacing.space4,
      children: _pairFields(fields),
    );
  }

  List<Widget> _pairFields(List<Widget> fields) {
    return <Widget>[
      for (int index = 0; index < fields.length; index += 2)
        Row(
          crossAxisAlignment: CrossAxisAlignment.start,
          spacing: AppSpacing.space4,
          children: <Widget>[
            Expanded(child: fields[index]),
            Expanded(
              child: index + 1 < fields.length
                  ? fields[index + 1]
                  : const SizedBox.shrink(),
            ),
          ],
        ),
    ];
  }

  Widget _buildWorkflowField() {
    final String doerText = describeDoer(
      task.doer,
      dependencies.workflowRepository.listWorkflows(),
    );
    return FormFieldBlock(
      label: 'Done by',
      children: <Widget>[Text(doerText)],
    );
  }

  List<Widget> _buildAgentFields(BuildContext context, OneAgentDoer doer) {
    final AgentCatalog catalog = dependencies.agentCatalogRepository.catalog;
    final AgentOffer? offer = catalog.findOffer(doer.agent);
    final AgentFieldSelects? selects = offer == null
        ? null
        : AgentFieldSelects(
            choice: fitChoiceToOffer(doer.choice, offer),
            catalog: catalog,
            runners: dependencies.runnerRepository.listRunners(),
            onChosen: (AgentChoice choice) => _changeAgent(context, choice),
          );

    return <Widget>[
      if (selects != null)
        FormFieldBlock(
          label: agentMenuLabel,
          children: <Widget>[selects.buildAgentSelect()],
        ),
      if (selects != null)
        FormFieldBlock(
          label: modelMenuLabel,
          children: <Widget>[selects.buildModelSelect(offer!)],
        ),
      if (offer != null && offer.efforts.isNotEmpty)
        FormFieldBlock(
          label: effortMenuLabel,
          children: <Widget>[selects!.buildEffortSelect(offer)],
        ),
      FormFieldBlock(
        label: 'Runs on',
        children: <Widget>[_buildRunnerSelect(context, doer)],
      ),
    ];
  }

  Widget _buildRunnerSelect(BuildContext context, OneAgentDoer doer) {
    return RunnerMenu(
      dependencies: dependencies,
      agent: doer.agent,
      switching: RunnerSwitching.possible,
    ).buildField(
      chosen: task.runsOn,
      onChosen: (RunnerTarget runsOn) =>
          _change(context, task.toDraft().withRunner(runsOn)),
    );
  }

  Widget _buildPlaceSelect(BuildContext context) {
    return SelectField<AgentPlace>(
      value: task.agentPlace,
      entries: <SelectEntry<AgentPlace>>[
        for (final AgentPlace place in AgentPlace.values)
          SelectOption<AgentPlace>(
            value: place,
            label: describeTaskPlaceTitle(place),
            detail: describeTaskPlaceDetail(place),
          ),
      ],
      onChanged: (AgentPlace place) =>
          _change(context, task.toDraft().withPlace(place)),
    );
  }

  Widget _buildApprovalSelect(BuildContext context) {
    return SelectField<ApprovalPolicy?>(
      value: task.approvalPolicy,
      entries: <SelectEntry<ApprovalPolicy?>>[
        SelectOption<ApprovalPolicy?>(
          value: null,
          label: 'Same as project',
          detail: _describeProjectPolicy(),
        ),
        for (final ApprovalPolicy policy in approvalPolicyChoiceOrder)
          SelectOption<ApprovalPolicy?>(
            value: policy,
            label: describeApprovalPolicyTitle(policy),
            detail: describeApprovalPolicyDetail(policy),
          ),
      ],
      onChanged: (ApprovalPolicy? policy) =>
          _change(context, task.toDraft().withApprovalPolicy(policy)),
    );
  }

  String _describeProjectPolicy() {
    final Project project = dependencies.projectRepository.findProject(
      task.projectId,
    );
    final ApprovalPolicy policy =
        project.approvalPolicy ??
        dependencies.workspaceRepository.currentWorkspace().approvalPolicy;
    return 'Now: ${describeApprovalPolicyTitle(policy)}';
  }

  void _changeAgent(BuildContext context, AgentChoice choice) {
    final OneAgentDoer doer = OneAgentDoer(
      choice.agent,
      model: choice.model,
      effort: choice.effort,
    );
    _change(context, task.toDraft().withDoer(doer));
  }

  void _change(BuildContext context, TaskDraft draft) {
    unawaited(
      runShowingRefusal(
        context: context,
        title: task.title,
        actionLabel: changeSettingLabel,
        action: () => dependencies.taskRepository.updateTask(task.id, draft),
      ),
    );
  }
}
