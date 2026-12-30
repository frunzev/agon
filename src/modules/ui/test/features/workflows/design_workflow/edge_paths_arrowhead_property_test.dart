import 'dart:math';
import 'dart:ui';

import 'package:agent_orchestration/features/workflows/design_workflow/canvas_geometry.dart';
import 'package:agent_orchestration/features/workflows/design_workflow/diagram_edges.dart';
import 'package:agent_orchestration/features/workflows/design_workflow/edge_paths.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import 'support/random_diagram_layouts.dart';

const double _floatTolerance = 0.05;
const double _probeStep = 1;
const double _arrowHalfWidth = CanvasMetrics.arrowLength / 2;

List<LoopRoute> _randomLoops(Random random) {
  final Workflow workflow = randomLaidOutWorkflow(random);
  return <LoopRoute>[
    for (final DiagramEdge edge in describeSavedEdges(workflow))
      if (edge.route case final LoopRoute loop) loop,
  ];
}

Offset? _findFinalHeading(LoopRoute route) {
  final List<PathMetric> metrics = buildEdgePath(route)
      .computeMetrics()
      .toList();
  if (metrics.isEmpty) {
    return null;
  }
  final PathMetric line = metrics.last;
  return line.getTangentForOffset(line.length)!.vector;
}

typedef _HeadedArrowhead = ({Offset heading, Path arrowhead, Offset tip});

List<_HeadedArrowhead> _randomHeadedArrowheads(Random random) {
  final List<_HeadedArrowhead> arrowheads = <_HeadedArrowhead>[];
  for (final LoopRoute route in _randomLoops(random)) {
    final Offset? heading = _findFinalHeading(route);
    if (heading == null) {
      continue;
    }
    final Path arrowhead = buildArrowhead(route);
    final Offset tip = route.corners.last;
    arrowheads.add((heading: heading, arrowhead: arrowhead, tip: tip));
  }
  return arrowheads;
}

void main() {
  test('test_build_arrowhead_property_points_along_the_line_end', () {
    final Random random = seededRandom(119101);

    for (int i = 0; i < propertyIterations; i += 1) {
      for (final (:Offset heading, :Path arrowhead, :Offset tip)
          in _randomHeadedArrowheads(random)) {
        expect(
          arrowhead.contains(tip - heading * _probeStep),
          isTrue,
          reason: 'heading $heading at $tip',
        );
        expect(arrowhead.contains(tip + heading * _probeStep), isFalse);
      }
    }
  });

  test('test_build_arrowhead_property_loops_point_left_into_target', () {
    final Random random = seededRandom(119102);

    for (int i = 0; i < propertyIterations; i += 1) {
      for (final LoopRoute route in _randomLoops(random)) {
        final Path arrowhead = buildArrowhead(route);
        final Offset tip = route.corners.last;
        const Offset rightward = Offset(_probeStep, 0);

        expect(arrowhead.contains(tip + rightward), isTrue);
        expect(arrowhead.contains(tip - rightward), isFalse);
      }
    }
  });

  test('test_build_arrowhead_property_is_finite_for_every_route', () {
    final Random random = seededRandom(119103);

    for (int i = 0; i < propertyIterations; i += 1) {
      for (final LoopRoute route in _randomLoops(random)) {
        expect(buildArrowhead(route).getBounds().isFinite, isTrue);
      }
    }
  });

  test('test_build_arrowhead_at_property_is_an_arrow_sized_triangle', () {
    final Random random = seededRandom(119104);

    for (int i = 0; i < propertyIterations; i += 1) {
      for (final LoopRoute route in _randomLoops(random)) {
        final Rect bounds = buildArrowhead(route).getBounds();
        final double longSide = max(bounds.width, bounds.height);
        final double shortSide = min(bounds.width, bounds.height);

        expect(longSide, closeTo(CanvasMetrics.arrowLength, _floatTolerance));
        expect(shortSide, closeTo(2 * _arrowHalfWidth, _floatTolerance));
      }
    }
  });

  test('test_build_arrowhead_at_property_base_sits_one_arrow_behind', () {
    final Random random = seededRandom(119105);

    for (int i = 0; i < propertyIterations; i += 1) {
      for (final (:Offset heading, :Path arrowhead, :Offset tip)
          in _randomHeadedArrowheads(random)) {
        final Offset baseMiddle = tip - heading * CanvasMetrics.arrowLength;

        expect(arrowhead.contains(baseMiddle + heading * _probeStep), isTrue);
        expect(arrowhead.contains(baseMiddle - heading * _probeStep), isFalse);
      }
    }
  });

  test('test_build_arrowhead_at_property_is_one_closed_outline', () {
    final Random random = seededRandom(119106);
    final double side = sqrt(
      CanvasMetrics.arrowLength * CanvasMetrics.arrowLength +
          _arrowHalfWidth * _arrowHalfWidth,
    );
    final double perimeter = 2 * side + 2 * _arrowHalfWidth;

    for (int i = 0; i < propertyIterations; i += 1) {
      for (final LoopRoute route in _randomLoops(random)) {
        final List<PathMetric> outlines = buildArrowhead(route)
            .computeMetrics()
            .toList();

        expect(outlines.length, 1);
        expect(outlines.single.isClosed, isTrue);
        expect(outlines.single.length, closeTo(perimeter, _floatTolerance));
      }
    }
  });
}
