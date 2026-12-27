import 'dart:async';

import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/models/agent_choice.dart';
import 'package:agent_orchestration/data/models/approval.dart';
import 'package:agent_orchestration/data/models/project.dart';
import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/presentation/agent_place_text.dart';
import 'package:agent_orchestration/presentation/approval_policy_text.dart';
import 'package:agent_orchestration/presentation/doer_text.dart';
import 'package:agent_orchestration/screens/chat/agent_field_selects.dart';
import 'package:agent_orchestration/screens/chat/message_box_selects.dart';
import 'package:agent_orchestration/screens/chat/runner_select.dart';
import 'package:agent_orchestration/screens/shared/action_refusal.dart';
import 'package:agent_orchestration/screens/shared/approval_policy_field.dart';
import 'package:agent_orchestration/screens/shared/setting_saves.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/widgets/forms/form_field_block.dart';
import 'package:agent_orchestration/widgets/forms/select_entry.dart';
import 'package:agent_orchestration/widgets/forms/select_field.dart';

const double _pairedFieldsMinimumWidth = 360;

class TaskSettings extends StatefulWidget {
  const TaskSettings({
    required this.task,
    required this.dependencies,
    super.key,
  });

  final Task task;
  final AppDependencies dependencies;

  @override
  State<TaskSettings> createState() => _TaskSettingsState();
}

class _TaskSettingsState extends State<TaskSettings> {
  late final SettingSaves<TaskDraft> _saves = SettingSaves<TaskDraft>(
    onChanged: _showLatest,
  );

  AppDependencies get _dependencies => widget.dependencies;

  TaskDraft get _settings => _saves.findLatest(widget.task.toDraft());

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
      _dependencies.workflowRepository.listWorkflows(),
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
        catalog: _dependencies.agentCatalogRepository.catalog,
        runners: _dependencies.runnerRepository.listRunners(),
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
      dependencies: _dependencies,
      subscription: doer.choice.subscription,
      switching: RunnerSwitching.possible,
    ).buildField(
      chosen: _settings.runsOn,
      onChosen: (RunnerTarget runsOn) =>
          _change(context, _settings.withRunner(runsOn)),
    );
  }

  Widget _buildPlaceSelect(BuildContext context) {
    return SelectField<AgentPlace>(
      value: _settings.agentPlace,
      entries: <SelectEntry<AgentPlace>>[
        for (final AgentPlace place in AgentPlace.values)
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
    final Project project = _dependencies.projectRepository.findProject(
      _settings.projectId,
    );
    final ApprovalPolicy policy =
        project.approvalPolicy ??
        _dependencies.workspaceRepository.currentWorkspace().approvalPolicy;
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
        action: () => _saves.save(settings, _updateTask),
      ),
    );
  }

  Future<void> _updateTask(TaskDraft settings) {
    return _dependencies.taskRepository.updateTask(widget.task.id, settings);
  }

  void _showLatest() {
    if (mounted) {
      setState(() {});
    }
  }
}
