import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/presentation/device_names.dart';
import 'package:agent_orchestration/screens/workflows.dart';

const String personKindText = 'You';
const String personTargetText = 'Waits for your answer';

final class DiagramNode {
  const DiagramNode({
    required this.position,
    required this.kindText,
    required this.name,
    required this.targetText,
    required this.stepKind,
  });

  final CanvasPosition position;
  final String kindText;
  final String name;
  final String? targetText;
  final StepKind stepKind;
}

String _describeNodeTarget(WorkflowAgent agent, DeviceNames deviceNames) {
  switch (agent.stepKind) {
    case StepKind.agent:
      return describeAgentTarget(agent.runsOn, deviceNames);
    case StepKind.person:
      return personTargetText;
  }
}

String _describeNodeKind(WorkflowAgent agent) {
  switch (agent.stepKind) {
    case StepKind.agent:
      return describeAgentKind(agent.kind);
    case StepKind.person:
      return personKindText;
  }
}

DiagramNode describeAgentNode({
  required WorkflowAgent agent,
  required DeviceNames deviceNames,
}) {
  return DiagramNode(
    position: agent.position,
    kindText: _describeNodeKind(agent),
    name: agent.name,
    targetText: _describeNodeTarget(agent, deviceNames),
    stepKind: agent.stepKind,
  );
}
