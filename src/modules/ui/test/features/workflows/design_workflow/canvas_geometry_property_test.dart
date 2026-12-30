import 'dart:math';
import 'dart:ui';

import 'package:agent_orchestration/features/workflows/design_workflow/canvas_geometry.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import 'support/random_canvas_points.dart';

const double _documentedStepWidth = 320;

CanvasPosition _shiftPosition(CanvasPosition position, Offset delta) {
  return CanvasPosition(
    horizontal: position.horizontal + delta.dx,
    vertical: position.vertical + delta.dy,
  );
}

List<CanvasPosition> _randomPositions(Random random) {
  final int count = random.nextInt(8);
  return <CanvasPosition>[
    for (int index = 0; index < count; index += 1)
      randomPlacedPosition(random, reach: ordinaryCanvasReach),
  ];
}

void main() {
  test('test_find_node_rect_property_step_size_at_its_position', () {
    final Random random = seededRandom(117301);

    for (int i = 0; i < propertyIterations; i += 1) {
      final CanvasPosition position = randomPlacedPosition(
        random,
        reach: hugeCanvasReach,
      );

      final double nodeHeight = 1 + random.nextDouble() * ordinaryCanvasReach;

      final Rect node = findNodeRect(position, nodeHeight: nodeHeight);

      expect(node.topLeft, Offset(position.horizontal, position.vertical));
      expect(node.width, closeTo(_documentedStepWidth, 1e-6));
      expect(node.height, closeTo(nodeHeight, 1e-6));
    }
  });

  test('test_find_node_rect_property_moves_with_its_position', () {
    final Random random = seededRandom(117302);

    for (int i = 0; i < propertyIterations; i += 1) {
      final CanvasPosition position = randomPlacedPosition(
        random,
        reach: ordinaryCanvasReach,
      );
      final Offset delta = randomCanvasPoint(
        random,
        reach: ordinaryCanvasReach,
      );

      final Rect moved = findNodeRect(
        _shiftPosition(position, delta),
        nodeHeight: CanvasMetrics.nodeHeight,
      );
      final Rect shifted = findNodeRect(
        position,
        nodeHeight: CanvasMetrics.nodeHeight,
      ).shift(delta);

      expectNearlySamePoint(moved.topLeft, shifted.topLeft, magnitude: 0);
      expectNearlySamePoint(
        moved.bottomRight,
        shifted.bottomRight,
        magnitude: 0,
      );
    }
  });

  test('test_find_node_rect_property_holds_its_centre_not_far_points', () {
    final Random random = seededRandom(117303);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Rect node = findNodeRect(
        randomPlacedPosition(random, reach: ordinaryCanvasReach),
        nodeHeight: CanvasMetrics.nodeHeight,
      );
      final double beyond = 1 + random.nextDouble() * ordinaryCanvasReach;

      expect(node.contains(node.center), isTrue);
      expect(node.contains(node.topLeft), isTrue);
      expect(node.contains(node.bottomRight.translate(beyond, 0)), isFalse);
      expect(node.contains(node.topLeft.translate(0, -beyond)), isFalse);
    }
  });

  test('test_measure_canvas_property_adds_the_end_margins', () {
    final Random random = seededRandom(117310);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Rect bounds = findNodesBounds(
        _randomPositions(random),
        nodeHeight: CanvasMetrics.nodeHeight,
      );

      final Size size = measureCanvas(bounds);

      expect(size.width, bounds.right + CanvasMetrics.endMarginHorizontal);
      expect(size.height, bounds.bottom + CanvasMetrics.endMarginVertical);
    }
  });

  test('test_measure_canvas_property_bigger_bounds_never_shrink', () {
    final Random random = seededRandom(117311);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Rect bounds = findNodesBounds(
        _randomPositions(random),
        nodeHeight: CanvasMetrics.nodeHeight,
      );
      final Rect grown = bounds.expandToInclude(
        findNodeRect(
          randomPlacedPosition(random, reach: ordinaryCanvasReach),
          nodeHeight: CanvasMetrics.nodeHeight,
        ),
      );

      final Size size = measureCanvas(bounds);
      final Size grownSize = measureCanvas(grown);

      expect(grownSize.width, greaterThanOrEqualTo(size.width));
      expect(grownSize.height, greaterThanOrEqualTo(size.height));
      expect(size.width, greaterThan(0));
      expect(size.height, greaterThan(0));
    }
  });

  test('test_find_nodes_bounds_property_order_does_not_matter', () {
    final Random random = seededRandom(117312);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<CanvasPosition> positions = _randomPositions(random);
      final List<CanvasPosition> shuffled = List<CanvasPosition>.of(positions);
      shuffled.shuffle(random);

      expect(
        findNodesBounds(shuffled, nodeHeight: CanvasMetrics.nodeHeight),
        findNodesBounds(positions, nodeHeight: CanvasMetrics.nodeHeight),
      );
    }
  });

  test('test_find_nodes_bounds_property_empty_or_one_step_is_exact', () {
    final Random random = seededRandom(117313);

    for (int i = 0; i < propertyIterations; i += 1) {
      final CanvasPosition position = randomPlacedPosition(
        random,
        reach: hugeCanvasReach,
      );

      final Rect lone = findNodesBounds(<CanvasPosition>[
        position,
      ], nodeHeight: CanvasMetrics.nodeHeight);

      expect(
        findNodesBounds(
          const <CanvasPosition>[],
          nodeHeight: CanvasMetrics.nodeHeight,
        ),
        Rect.zero,
      );
      expect(
        lone,
        findNodeRect(position, nodeHeight: CanvasMetrics.nodeHeight),
      );
      expect(lone.isFinite, isTrue);
    }
  });
}
