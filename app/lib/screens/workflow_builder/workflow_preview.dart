import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/presentation/device_names.dart';
import 'package:agent_orchestration/screens/workflow_builder.dart';

const double _previewHeight = 440;

class WorkflowPreview extends StatelessWidget {
  const WorkflowPreview({
    required this.steps,
    required this.connections,
    required this.deviceNames,
    super.key,
  });

  final List<WorkflowAgent> steps;
  final List<AgentConnection> connections;
  final DeviceNames deviceNames;

  @override
  Widget build(BuildContext context) {
    return SizedBox(
      height: _previewHeight,
      child: ReadOnlyWorkflowDiagram(
        nodes: <DiagramNode>[
          for (final WorkflowAgent step in steps)
            describeAgentNode(agent: step, deviceNames: deviceNames),
        ],
        edges: describeDiagramEdges(agents: steps, connections: connections),
      ),
    );
  }
}
