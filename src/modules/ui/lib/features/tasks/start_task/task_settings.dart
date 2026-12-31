import 'dart:async';

import 'package:agent_orchestration/features/agents/api.dart';
import 'package:agent_orchestration/features/tasks/approve_request/api.dart';
import 'package:agent_orchestration/shared/chat/message_box_selects.dart';
import 'package:agent_orchestration/shared/chat/runner_select.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/agent_choice.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/rules/place_offers.dart';
import 'package:agent_orchestration/shared/parts/action_refusal.dart';
import 'package:agent_orchestration/shared/parts/setting_saves.dart';
import 'package:agent_orchestration/shared/presentation/agent_place_text.dart';
import 'package:agent_orchestration/shared/presentation/approval_policy_text.dart';
import 'package:agent_orchestration/shared/presentation/doer_text.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/widgets/forms/form_field_block.dart';
import 'package:agent_orchestration/shared/widgets/forms/select_entry.dart';
import 'package:agent_orchestration/shared/widgets/forms/select_field.dart';
import 'package:flutter/widgets.dart';

const double _pairedFieldsMinimumWidth = 360;

class TaskSettings extends StatelessWidget {
  const TaskSettings({
    required this.task,
    required this.saves,
    required this.dependencies,
    super.key,
  });

  final Task task;
  final SettingSaves<TaskDraft> saves;
  final AppDependencies dependencies;

  TaskDraft get _settings => saves.findLatest(task.toDraft());

  @override
  Widget build(BuildContext context) {
    return LayoutBuilder(builder: _buildFields);
  }

  Widget _buildFields(BuildContext context, BoxConstraints constraints) {
    final TaskDoer doer = _settings.doer;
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

    final bool fitsPairs = constraints.maxWidth >= _pairedFieldsMinimumWidth;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      spacing: AppSpacing.space4,
      children: fitsPairs ? _pairFields(fields) : fields,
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
      _settings.doer,
      dependencies.workflowRepository.listWorkflows(),
    );
    return FormFieldBlock(
      label: 'Done by',
      children: <Widget>[Text(doerText)],
    );
  }

  List<Widget> _buildAgentFields(BuildContext context, OneAgentDoer doer) {
    return <Widget>[
      ...buildAgentFields(
        choice: doer.choice,
        catalog: dependencies.agentCatalogRepository.catalog,
        runners: dependencies.runnerRepository.listRunners(),
        onChosen: (AgentChoice choice) => _changeAgent(context, choice),
      ),
      FormFieldBlock(
        label: runsOnFieldLabel,
        children: <Widget>[_buildRunnerSelect(context, doer)],
      ),
    ];
  }

  Widget _buildRunnerSelect(BuildContext context, OneAgentDoer doer) {
    return RunnerMenu(
      dependencies: dependencies,
      subscription: doer.choice.subscription,
      switching: RunnerSwitching.possible,
    ).buildField(
      chosen: _settings.runsOn,
      onChosen: (RunnerTarget runsOn) =>
          _change(context, _settings.withRunner(runsOn)),
    );
  }

  Widget _buildPlaceSelect(BuildContext context) {
    final List<AgentPlace> places = listTaskPlaces(
      dependencies.runnerRepository.listRunners(),
    );
    return SelectField<AgentPlace>(
      value: findShownPlace(places, _settings.agentPlace),
      entries: <SelectEntry<AgentPlace>>[
        for (final AgentPlace place in places)
          SelectOption<AgentPlace>(
            value: place,
            label: describeTaskPlaceTitle(place),
            detail: describeTaskPlaceDetail(place),
          ),
      ],
      onChanged: (AgentPlace place) =>
          _change(context, _settings.withPlace(place)),
    );
  }

  Widget _buildApprovalSelect(BuildContext context) {
    return ApprovalPolicySelect(
      chosen: _settings.approvalPolicy,
      inheritedLabel: 'Same as project',
      inheritedDetail: _describeProjectPolicy(),
      onChanged: (ApprovalPolicy? policy) =>
          _change(context, _settings.withApprovalPolicy(policy)),
    );
  }

  String _describeProjectPolicy() {
    final Project project = dependencies.projectRepository.findProject(
      _settings.projectId,
    );
    final ApprovalPolicy policy =
        project.approvalPolicy ??
        dependencies.workspaceRepository.currentWorkspace().approvalPolicy;
    return 'Now: ${describeApprovalPolicyTitle(policy)}';
  }

  void _changeAgent(BuildContext context, AgentChoice choice) {
    final OneAgentDoer doer = OneAgentDoer(
      choice.agent,
      subscriptionNumber: choice.subscriptionNumber,
      model: choice.model,
      effort: choice.effort,
    );
    _change(context, _settings.withDoer(doer));
  }

  void _change(BuildContext context, TaskDraft settings) {
    unawaited(
      runShowingRefusal(
        context: context,
        title: settings.title,
        actionLabel: changeSettingLabel,
        action: () => saves.save(settings, _updateTask),
      ),
    );
  }

  Future<void> _updateTask(TaskDraft settings) {
    return dependencies.taskRepository.updateTask(task.id, settings);
  }
}
