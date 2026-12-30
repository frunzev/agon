import 'dart:math';

import 'package:agent_orchestration/features/workflows/design_workflow/canvas_geometry.dart';
import 'package:agent_orchestration/features/workflows/design_workflow/diagram_edges.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_branching_workflows.dart';
import '../../../support/random_inputs.dart';
import 'support/random_diagram_layouts.dart';

void main() {
  test('test_describe_diagram_edges_property_one_edge_per_connection', () {
    final Random random = seededRandom(9801);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Workflow workflow = randomBranchingWorkflow(random);
      final List<DiagramEdge> edges = describeDiagramEdges(
        agents: workflow.agents,
        connections: workflow.connections,
        nodeHeight: CanvasMetrics.nodeHeight,
      );

      expect(edges.length, workflow.connections.length);
      for (int index = 0; index < edges.length; index += 1) {
        final bool isLoop = workflow.connections[index].isLoop;
        expect(edges[index].line == EdgeLine.dashed, isLoop);
        expect(edges[index].route is LoopRoute, isLoop);
      }
    }
  });

  test('test_describe_connection_label_property_names_outcome_and_rounds', () {
    final Random random = seededRandom(9802);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Workflow workflow = randomBranchingWorkflow(random);

      for (final AgentConnection connection in workflow.connections) {
        final String? label = describeConnectionLabel(connection);
        final String? condition = connection.condition;
        final int? roundLimit = connection.roundLimit;

        if (roundLimit != null) {
          expect(label, '$condition · ≤ $roundLimit');
        } else {
          expect(label, condition);
        }
      }
    }
  });

  test('test_find_curve_point_property_ends_are_the_curve_ends', () {
    final Random random = seededRandom(9805);

    for (int i = 0; i < propertyIterations; i += 1) {
      final EdgeCurve curve = randomDrawnCurve(random, reach: farCanvasReach);

      expect(findCurvePoint(curve, 0), curve.start);
      expect(findCurvePoint(curve, 1), curve.end);
    }
  });

  test('test_find_label_centre_property_loops_label_their_outer_part', () {
    final Random random = seededRandom(9808);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Workflow workflow = randomBranchingWorkflow(random);
      final List<DiagramEdge> edges = describeSavedEdges(workflow);

      for (final DiagramEdge edge in edges) {
        final EdgeRoute route = edge.route;
        final Offset centre = findLabelCentre(route);
        switch (route) {
          case EdgeCurve():
            expect(centre, findCurvePoint(route, 0.5));
          case LoopRoute():
            expect(centre, route.labelArea.center);
        }
      }
    }
  });
}
