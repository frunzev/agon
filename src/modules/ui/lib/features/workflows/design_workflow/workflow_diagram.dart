import 'package:agent_orchestration/features/workflows/design_workflow/agent_node_box.dart';
import 'package:agent_orchestration/features/workflows/design_workflow/diagram_edges.dart';
import 'package:agent_orchestration/features/workflows/design_workflow/diagram_edges_painter.dart';
import 'package:agent_orchestration/features/workflows/design_workflow/diagram_nodes.dart';
import 'package:agent_orchestration/features/workflows/design_workflow/edge_label.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:flutter/widgets.dart';

const Offset _centeredOnPoint = Offset(-0.5, -0.5);

class WorkflowDiagram extends StatelessWidget {
  const WorkflowDiagram({
    required this.size,
    required this.nodes,
    required this.edges,
    required this.onStepPressed,
    super.key,
  });

  final Size size;
  final List<DiagramNode> nodes;
  final List<DiagramEdge> edges;
  final ValueChanged<WorkflowAgentId>? onStepPressed;

  @override
  Widget build(BuildContext context) {
    final ValueChanged<WorkflowAgentId>? press = onStepPressed;
    return SizedBox.fromSize(
      size: size,
      child: Stack(
        clipBehavior: Clip.none,
        children: <Widget>[
          Positioned.fill(
            child: CustomPaint(
              painter: DiagramEdgesPainter(
                edges: edges,
                color: context.colors.lineStrong,
              ),
            ),
          ),
          for (final DiagramNode node in nodes)
            Positioned(
              left: node.position.horizontal,
              top: node.position.vertical,
              child: AgentNodeBox(
                node: node,
                onPressed: press == null ? null : () => press(node.stepId),
              ),
            ),
          for (final DiagramEdge edge in edges) ..._buildLabel(edge),
        ],
      ),
    );
  }

  List<Widget> _buildLabel(DiagramEdge edge) {
    final String? label = edge.label;
    if (label == null) {
      return const <Widget>[];
    }

    final Offset centre = findLabelCentre(edge.route);
    return <Widget>[
      Positioned(
        left: centre.dx,
        top: centre.dy,
        child: FractionalTranslation(
          translation: _centeredOnPoint,
          child: IgnorePointer(child: EdgeLabelBox(label: label)),
        ),
      ),
    ];
  }
}
