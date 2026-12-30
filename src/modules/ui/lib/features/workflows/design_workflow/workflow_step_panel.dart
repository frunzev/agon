import 'package:agent_orchestration/features/agents/api.dart';
import 'package:agent_orchestration/features/tasks/api.dart';
import 'package:agent_orchestration/features/workflows/design_workflow/diagram_nodes.dart';
import 'package:agent_orchestration/shared/chat/message_box_selects.dart';
import 'package:agent_orchestration/shared/chat/runner_select.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/agent_choice.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/library.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/parts/muted_note.dart';
import 'package:agent_orchestration/shared/presentation/approval_policy_text.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/forms/form_field_block.dart';
import 'package:agent_orchestration/shared/widgets/label_chip.dart';
import 'package:flutter/material.dart';

const String stepChangeHint =
    'A change here needs your signature before it runs.';
const String _skillsLabel = 'Skills';
const String _taskPolicyLabel = 'Same as task';
const String _taskPolicyDetail = 'The task that runs it decides';

class WorkflowStepPanel extends StatelessWidget {
  const WorkflowStepPanel({
    required this.step,
    required this.dependencies,
    required this.onChanged,
    super.key,
  });

  final WorkflowAgent step;
  final AppDependencies dependencies;
  final ValueChanged<WorkflowAgent> onChanged;

  @override
  Widget build(BuildContext context) {
    final AgentChoice? choice = step.choice;

    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      spacing: AppSpacing.space4,
      children: <Widget>[
        Semantics(
          header: true,
          child: Text(step.name, style: context.textStyles.bodyBold),
        ),
        Text(step.task),
        if (step.stepKind == StepKind.person)
          const MutedNote(personTargetText),
        if (step.stepKind == StepKind.agent && choice != null) ...<Widget>[
          ..._buildAgentSettings(choice),
          Text(stepChangeHint, style: context.textStyles.smallMuted),
        ],
      ],
    );
  }

  List<Widget> _buildAgentSettings(AgentChoice choice) {
    return <Widget>[
      ...buildAgentFields(
        choice: choice,
        catalog: dependencies.agentCatalogRepository.catalog,
        runners: dependencies.runnerRepository.listRunners(),
        onChosen: (AgentChoice chosen) => onChanged(step.withChoice(chosen)),
      ),
      FormFieldBlock(
        label: runsOnFieldLabel,
        children: <Widget>[_buildRunnerSelect(choice)],
      ),
      FormFieldBlock(
        label: approvalPolicyLabel,
        children: <Widget>[_buildApprovalSelect()],
      ),
      if (step.skills.isNotEmpty)
        FormFieldBlock(
          label: _skillsLabel,
          children: <Widget>[ChipList(_listSkillNames())],
        ),
    ];
  }

  Widget _buildRunnerSelect(AgentChoice choice) {
    return RunnerMenu(
      dependencies: dependencies,
      subscription: choice.subscription,
      switching: RunnerSwitching.possible,
    ).buildField(
      chosen: step.runsOn,
      onChosen: (RunnerTarget runsOn) =>
          onChanged(step.copyWith(runsOn: runsOn)),
    );
  }

  Widget _buildApprovalSelect() {
    return ApprovalPolicySelect(
      chosen: step.approvalPolicy,
      inheritedLabel: _taskPolicyLabel,
      inheritedDetail: _taskPolicyDetail,
      onChanged: (ApprovalPolicy? policy) =>
          onChanged(step.withApprovalPolicy(policy)),
    );
  }

  List<String> _listSkillNames() {
    return <String>[
      for (final Skill skill in dependencies.skillRepository.listSkills())
        if (step.skills.contains(skill.id)) skill.name,
    ];
  }
}
