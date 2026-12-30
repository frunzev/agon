import 'package:agent_orchestration/features/workflows/design_workflow/canvas_geometry.dart';
import 'package:agent_orchestration/features/workflows/design_workflow/canvas_view.dart';
import 'package:agent_orchestration/features/workflows/design_workflow/diagram_edges.dart';
import 'package:agent_orchestration/features/workflows/design_workflow/diagram_nodes.dart';
import 'package:agent_orchestration/features/workflows/design_workflow/workflow_diagram.dart';
import 'package:agent_orchestration/features/workflows/design_workflow/zoomable_canvas.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:flutter/material.dart';

class ReadOnlyWorkflowDiagram extends StatefulWidget {
  const ReadOnlyWorkflowDiagram({
    required this.diagramBounds,
    required this.nodes,
    required this.edges,
    required this.onStepPressed,
    super.key,
  });

  final Rect diagramBounds;
  final List<DiagramNode> nodes;
  final List<DiagramEdge> edges;
  final ValueChanged<WorkflowAgentId>? onStepPressed;

  @override
  State<ReadOnlyWorkflowDiagram> createState() =>
      _ReadOnlyWorkflowDiagramState();
}

class _ReadOnlyWorkflowDiagramState extends State<ReadOnlyWorkflowDiagram> {
  final ValueNotifier<CanvasView?> _movedView = ValueNotifier<CanvasView?>(
    null,
  );

  @override
  void didUpdateWidget(ReadOnlyWorkflowDiagram oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.diagramBounds != widget.diagramBounds) {
      _movedView.value = null;
    }
  }

  @override
  void dispose() {
    _movedView.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return ZoomableCanvas(
      movedView: _movedView,
      diagramBounds: widget.diagramBounds,
      child: WorkflowDiagram(
        size: measureCanvas(widget.diagramBounds),
        nodes: widget.nodes,
        edges: widget.edges,
        onStepPressed: widget.onStepPressed,
      ),
    );
  }
}
