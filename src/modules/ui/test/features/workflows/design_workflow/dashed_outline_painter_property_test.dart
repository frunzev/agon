import 'dart:math';
import 'dart:ui';

import 'package:agent_orchestration/features/workflows/design_workflow/dashed_outline_painter.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/recorded_canvas_calls.dart';

const double _smallestSide = 40;
const double _sideSpread = 400;
const double _boundsTolerance = 0.05;
const double _longestDash = 3;

Color _randomColor(Random random) => Color(0xFF000000 + random.nextInt(1000));

void main() {
  test('test_paint_property_short_dashes_inside_the_box_in_its_color', () {
    final Random random = seededRandom(119401);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Size size = Size(
        _smallestSide + random.nextDouble() * _sideSpread,
        _smallestSide + random.nextDouble() * _sideSpread,
      );
      final Color color = _randomColor(random);
      final RecordingCanvas canvas = RecordingCanvas();

      DashedOutlinePainter(color: color).paint(canvas, size);

      final Rect box = (Offset.zero & size).inflate(_boundsTolerance);
      expect(canvas.paths.length, greaterThan(1));
      for (final RecordedPath dash in canvas.paths) {
        final Rect painted = dash.bounds.inflate(dash.paint.strokeWidth / 2);

        expect(box.expandToInclude(painted), box);
        expect(
          dash.bounds.longestSide,
          lessThan(_longestDash + _boundsTolerance),
        );
        expect(dash.paint.color, isSameColorAs(color));
      }
    }
  });

  test('test_should_repaint_property_only_for_another_color', () {
    final Random random = seededRandom(119402);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Color first = _randomColor(random);
      final Color second = _randomColor(random);

      expect(
        DashedOutlinePainter(color: first)
            .shouldRepaint(DashedOutlinePainter(color: second)),
        first != second,
      );
    }
  });
}
