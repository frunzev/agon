import 'package:agent_orchestration/shared/data/models/agent_catalog.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/presentation/agent_choice_text.dart';
import 'package:agent_orchestration/shared/presentation/device_names.dart';
import 'package:agent_orchestration/shared/presentation/runner_target_text.dart';

const String personKindText = 'You';
const String personTargetText = 'Waits for your answer';
const String addingStepText = 'Adding this step';
const double _wideStepSpread = 2;

final class DiagramNode {
  const DiagramNode({
    required this.stepId,
    required this.position,
    required this.agent,
    required this.kindText,
    required this.name,
    required this.targetText,
    required this.stepKind,
    required this.isSelected,
    required this.isBeingAdded,
  });

  final WorkflowAgentId stepId;
  final CanvasPosition position;
  final AgentKind? agent;
  final String kindText;
  final String name;
  final String? targetText;
  final StepKind stepKind;
  final bool isSelected;
  final bool isBeingAdded;
}

List<WorkflowAgent> spreadWideSteps(List<WorkflowAgent> steps) {
  return <WorkflowAgent>[
    for (final WorkflowAgent step in steps)
      step.copyWith(
        position: CanvasPosition(
          horizontal: step.position.horizontal * _wideStepSpread,
          vertical: step.position.vertical,
        ),
      ),
  ];
}

DiagramNode describeAgentNode({
  required WorkflowAgent agent,
  required DeviceNames deviceNames,
  required AgentCatalog catalog,
  required WorkflowAgentId? selectedStepId,
  required WorkflowAgentId? addingStepId,
}) {
  final bool isPerson = agent.stepKind == StepKind.person;
  final bool isBeingAdded = agent.id == addingStepId;
  final String targetText = isPerson
      ? personTargetText
      : describeRunnerTargetText(agent.runsOn, deviceNames);

  final String personText = isBeingAdded ? personTargetText : personKindText;

  return DiagramNode(
    stepId: agent.id,
    position: agent.position,
    agent: isPerson ? null : agent.kind,
    kindText: isPerson
        ? personText
        : describeAgentChoice(choice: agent.choice, catalog: catalog),
    name: agent.name,
    targetText: isBeingAdded ? addingStepText : targetText,
    stepKind: agent.stepKind,
    isSelected: agent.id == selectedStepId,
    isBeingAdded: isBeingAdded,
  );
}
