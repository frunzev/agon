import 'dart:math';

import 'package:agent_orchestration/features/workflows/design_workflow/canvas_frame.dart';
import 'package:agent_orchestration/shared/theme/app_palettes.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/recorded_canvas_calls.dart';
import '../../../support/screens/random_page_windows.dart';

const double _dotSpacing = AppSpacing.space4;
const double _largestSide = 900;
final DotGridPainter _painter = DotGridPainter(
  dotColor: lightAppColors.lineStrong,
);
const Key _childKey = Key('canvas-child');

Size _randomSize(Random random) {
  return Size(
    random.nextDouble() * _largestSide,
    random.nextDouble() * _largestSide,
  );
}

int _countGridSteps(double extent) {
  int count = 0;
  for (double place = _dotSpacing / 2; place < extent; place += _dotSpacing) {
    count += 1;
  }
  return count;
}

Future<void> _pumpFrame(WidgetTester tester, Random random) async {
  await pumpPageInRandomWindow(
    tester,
    random: random,
    page: const Padding(
      padding: EdgeInsets.all(AppSpacing.space4),
      child: CanvasFrame(child: SizedBox.expand(key: _childKey)),
    ),
  );
}

void main() {
  test('test_dot_grid_painter_paint_property_one_dot_per_grid_tile', () {
    final Random random = seededRandom(1162101);
    for (int i = 0; i < propertyIterations; i += 1) {
      final Size size = _randomSize(random);
      final RecordingCanvas canvas = RecordingCanvas();

      _painter.paint(canvas, size);

      expect(
        canvas.circles.length,
        _countGridSteps(size.width) * _countGridSteps(size.height),
      );
    }
  });

  test('test_dot_grid_painter_paint_property_dots_centered_in_tiles', () {
    final Random random = seededRandom(1162102);
    for (int i = 0; i < propertyIterations; i += 1) {
      final Size size = _randomSize(random);
      final RecordingCanvas canvas = RecordingCanvas();

      _painter.paint(canvas, size);

      for (final RecordedCircle dot in canvas.circles) {
        expect((Offset.zero & size).contains(dot.center), isTrue);
        final double column = (dot.center.dx - _dotSpacing / 2) / _dotSpacing;
        final double row = (dot.center.dy - _dotSpacing / 2) / _dotSpacing;
        expect(column, closeTo(column.roundToDouble(), 1e-9));
        expect(row, closeTo(row.roundToDouble(), 1e-9));
      }
    }
  });

  test('test_dot_grid_painter_paint_property_thin_strong_line_dots', () {
    final Random random = seededRandom(1162103);
    for (int i = 0; i < propertyIterations; i += 1) {
      final RecordingCanvas canvas = RecordingCanvas();

      _painter.paint(canvas, _randomSize(random));

      for (final RecordedCircle dot in canvas.circles) {
        expect(dot.radius, AppBorders.thin);
        expect(dot.color.toARGB32(), lightAppColors.lineStrong.toARGB32());
      }
    }
  });

  test('test_dot_grid_painter_should_repaint_property_only_new_colors', () {
    final DotGridPainter twin = DotGridPainter(
      dotColor: lightAppColors.lineStrong,
    );
    final DotGridPainter dark = DotGridPainter(
      dotColor: darkAppColors.lineStrong,
    );

    expect(_painter.shouldRepaint(twin), isFalse);
    expect(_painter.shouldRepaint(dark), isTrue);
  });

  test(
    'test_dot_grid_painter_should_repaint_property_same_dots_each_paint',
    () {
      final Random random = seededRandom(1162107);
      for (int i = 0; i < propertyIterations; i += 1) {
        final Size size = _randomSize(random);
        final RecordingCanvas first = RecordingCanvas();
        final RecordingCanvas second = RecordingCanvas();

        _painter.paint(first, size);
        _painter.paint(second, size);

        expect(first.circles.length, second.circles.length);
        for (int index = 0; index < first.circles.length; index += 1) {
          expect(first.circles[index].center, second.circles[index].center);
        }
      }
    },
  );

  testWidgets('test_canvas_frame_build_property_child_fills_the_frame', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1162104);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      await _pumpFrame(tester, random);

      expect(tester.takeException(), isNull, reason: 'round $i');
      expect(
        tester.getSize(find.byKey(_childKey)),
        tester.getSize(find.byType(CanvasFrame)),
      );
    }
  });

  testWidgets('test_canvas_frame_build_property_sunken_rounded_and_lined', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1162105);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      await _pumpFrame(tester, random);
      final DecoratedBox box = tester.widget(
        find.descendant(
          of: find.byType(CanvasFrame),
          matching: find.byType(DecoratedBox),
        ),
      );
      final BoxDecoration decoration = box.decoration as BoxDecoration;
      final ClipRRect clip = tester.widget(
        find.descendant(
          of: find.byType(CanvasFrame),
          matching: find.byType(ClipRRect),
        ),
      );

      expect(decoration.color, lightAppColors.sunken);
      expect((decoration.border! as Border).top.color, lightAppColors.line);
      expect(decoration.borderRadius, BorderRadius.circular(AppRadii.panel));
      expect(clip.borderRadius, BorderRadius.circular(AppRadii.panel));
    }
  });

  testWidgets('test_canvas_frame_build_property_dots_behind_the_child', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1162106);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      await _pumpFrame(tester, random);
      final CustomPaint paint = tester.widget(
        find.ancestor(
          of: find.byKey(_childKey),
          matching: find.byWidgetPredicate(
            (Widget widget) =>
                widget is CustomPaint && widget.painter is DotGridPainter,
          ),
        ),
      );

      expect(paint.foregroundPainter, isNull);
      expect(paint.painter, isA<DotGridPainter>());
    }
  });
}
