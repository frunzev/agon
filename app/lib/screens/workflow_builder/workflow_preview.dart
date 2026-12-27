import 'dart:math';

import 'package:flutter/material.dart';

import 'package:agent_orchestration/data/models/agent_catalog.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/presentation/device_names.dart';
import 'package:agent_orchestration/screens/workflow_builder/canvas_geometry.dart';
import 'package:agent_orchestration/screens/workflow_builder/canvas_view.dart';
import 'package:agent_orchestration/screens/workflow_builder/diagram_bounds.dart';
import 'package:agent_orchestration/screens/workflow_builder/diagram_edges.dart';
import 'package:agent_orchestration/screens/workflow_builder/diagram_nodes.dart';
import 'package:agent_orchestration/screens/workflow_builder/read_only_workflow_diagram.dart';
import 'package:agent_orchestration/screens/workflow_builder/step_column.dart';
import 'package:agent_orchestration/theme/layout_density.dart';

const double _tallestPreview = 720;

class WorkflowPreview extends StatelessWidget {
  const WorkflowPreview({
    required this.steps,
    required this.connections,
    required this.deviceNames,
    required this.catalog,
    this.selectedStepId,
    this.addingStepId,
    this.onStepPressed,
    super.key,
  });

  final List<WorkflowAgent> steps;
  final List<AgentConnection> connections;
  final DeviceNames deviceNames;
  final AgentCatalog catalog;
  final WorkflowAgentId? selectedStepId;
  final WorkflowAgentId? addingStepId;
  final ValueChanged<WorkflowAgentId>? onStepPressed;

  @override
  Widget build(BuildContext context) {
    final double nodeHeight = CanvasMetrics.nodeHeightFor(
      LayoutDensity.of(context),
    );
    final List<WorkflowAgent> drawnSteps = arrangeSteps(
      steps,
      nodeHeight: nodeHeight,
    );
    final List<DiagramEdge> edges = describeDiagramEdges(
      agents: drawnSteps,
      connections: connections,
      nodeHeight: nodeHeight,
    );
    final Rect bounds = findDiagramBounds(
      positions: <CanvasPosition>[
        for (final WorkflowAgent step in drawnSteps) step.position,
      ],
      edges: edges,
      nodeHeight: nodeHeight,
    );

    return SizedBox(
      height: min(
        bounds.inflate(CanvasZoom.fitMargin).height,
        _tallestPreview,
      ),
      child: ReadOnlyWorkflowDiagram(
        diagramBounds: bounds,
        nodes: <DiagramNode>[
          for (final WorkflowAgent step in drawnSteps)
            describeAgentNode(
              agent: step,
              deviceNames: deviceNames,
              catalog: catalog,
              selectedStepId: selectedStepId,
              addingStepId: addingStepId,
            ),
        ],
        edges: edges,
        onStepPressed: onStepPressed,
      ),
    );
  }
}
