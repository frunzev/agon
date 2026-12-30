import 'dart:math';
import 'dart:ui';

import 'package:agent_orchestration/features/workflows/design_workflow/canvas_geometry.dart';
import 'package:agent_orchestration/features/workflows/design_workflow/diagram_bounds.dart';
import 'package:agent_orchestration/features/workflows/design_workflow/diagram_edges.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_branching_workflows.dart';
import '../../../support/random_inputs.dart';

const double _tolerance = 1e-6;

final class _DrawnDiagram {
  const _DrawnDiagram({required this.positions, required this.edges});

  final List<CanvasPosition> positions;
  final List<DiagramEdge> edges;

  Rect findBounds() {
    return findDiagramBounds(
      positions: positions,
      edges: edges,
      nodeHeight: CanvasMetrics.nodeHeight,
    );
  }

  List<Offset> findLoopPoints() {
    final List<Offset> loopPoints = <Offset>[];
    for (final DiagramEdge edge in edges) {
      final EdgeRoute route = edge.route;
      if (route is LoopRoute) {
        loopPoints.addAll(route.corners);
        loopPoints.add(route.labelArea.topLeft);
        loopPoints.add(route.labelArea.bottomRight);
      }
    }
    return loopPoints;
  }
}

_DrawnDiagram _randomDrawnDiagram(Random random) {
  final Workflow workflow = randomBranchingWorkflow(random);

  return _DrawnDiagram(
    positions: <CanvasPosition>[
      for (final WorkflowAgent agent in workflow.agents) agent.position,
    ],
    edges: describeDiagramEdges(
      agents: workflow.agents,
      connections: workflow.connections,
      nodeHeight: CanvasMetrics.nodeHeight,
    ),
  );
}

void main() {
  test('test_find_diagram_bounds_property_holds_steps_loops_and_labels', () {
    final Random random = seededRandom(9921);

    for (int i = 0; i < propertyIterations; i += 1) {
      final _DrawnDiagram diagram = _randomDrawnDiagram(random);

      final Rect bounds = diagram.findBounds();

      final Rect nodesBounds = findNodesBounds(
        diagram.positions,
        nodeHeight: CanvasMetrics.nodeHeight,
      );
      final Rect allowed = bounds.inflate(_tolerance);
      expect(allowed.expandToInclude(nodesBounds), allowed);
      for (final Offset point in diagram.findLoopPoints()) {
        expect(allowed.contains(point), isTrue, reason: '$point');
      }
    }
  });

  test('test_measure_canvas_property_reaches_past_every_loop', () {
    final Random random = seededRandom(9922);

    for (int i = 0; i < propertyIterations; i += 1) {
      final _DrawnDiagram diagram = _randomDrawnDiagram(random);

      final Size size = measureCanvas(diagram.findBounds());

      for (final Offset point in diagram.findLoopPoints()) {
        expect(point.dx, lessThan(size.width));
        expect(point.dy, lessThan(size.height));
      }
    }
  });
}
