import 'dart:math';
import 'dart:ui';

import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/screens/workflow_builder.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import '../../support/random_workflows.dart';

List<CanvasPosition> _positionsOf(List<WorkflowAgent> agents) {
  return <CanvasPosition>[
    for (final WorkflowAgent agent in agents) agent.position,
  ];
}

void main() {
  test('test_measure_canvas_property_every_node_fits_inside', () {
    final Random random = seededRandom(8801);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<WorkflowAgent> agents = randomAgents(random);
      final Size size = measureCanvas(findNodesBounds(_positionsOf(agents)));

      for (final WorkflowAgent agent in agents) {
        final Rect node = findNodeRect(agent.position);
        expect(node.right, lessThan(size.width));
        expect(node.bottom, lessThan(size.height));
      }
    }
  });

  test('test_build_edge_curve_property_runs_between_the_ports', () {
    final Random random = seededRandom(8802);

    for (int i = 0; i < propertyIterations; i += 1) {
      final CanvasPosition from = randomCanvasPosition(random);
      final CanvasPosition to = randomCanvasPosition(random);
      final EdgeCurve curve = buildEdgeCurve(from: from, to: to);

      expect(curve.start.dx, findOutputPort(from).dx);
      expect(curve.start.dy, greaterThan(findOutputPort(from).dy));
      expect(curve.end.dx, findInputPort(to).dx);
      expect(curve.end.dy, lessThan(findInputPort(to).dy));
      expect(curve.controlStart.dx, curve.start.dx);
      expect(curve.controlEnd.dx, curve.end.dx);
    }
  });
}
