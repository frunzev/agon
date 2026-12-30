import 'dart:math';
import 'dart:ui';

import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/icons/app_icon_painter.dart';
import 'package:agent_orchestration/shared/icons/icon_path_parser.dart';
import 'package:agent_orchestration/shared/icons/icon_shape.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import 'support/icon_shape_marks.dart';
import 'support/random_icon_paths.dart';
import 'support/recording_canvas.dart';

const double _largestSide = 400;
const double _boundsTolerance = 1e-3;
const int _colorSpan = 1 << 32;

Color _randomColor(Random random) => Color(random.nextInt(_colorSpan));

Size _randomSize(Random random) {
  return Size(
    random.nextDouble() * _largestSide,
    random.nextDouble() * _largestSide,
  );
}

RecordingCanvas _paintIcon(AppIconPainter painter, Size size) {
  final RecordingCanvas canvas = RecordingCanvas();
  painter.paint(canvas, size);
  return canvas;
}

typedef _PaintedIcon = ({
  AppIconKind kind,
  Color color,
  RecordingCanvas canvas,
});

_PaintedIcon _paintRandomIcon(Random random) {
  final AppIconKind kind = pickOne(random, AppIconKind.values);
  final Color color = _randomColor(random);
  final AppIconPainter painter = AppIconPainter(kind: kind, color: color);
  final RecordingCanvas canvas = _paintIcon(painter, _randomSize(random));
  return (kind: kind, color: color, canvas: canvas);
}

List<String> _describeShapes(RecordingCanvas canvas) {
  final List<String> descriptions = <String>[];
  for (final Path path in canvas.paths) {
    descriptions.add(describePathGeometry(path));
  }
  return descriptions;
}

void main() {
  test('test_app_icon_painter_constructor_property_keeps_kind_and_color', () {
    final Random random = seededRandom(90701);

    for (int i = 0; i < propertyIterations; i += 1) {
      final AppIconKind kind = pickOne(random, AppIconKind.values);
      final Color color = _randomColor(random);

      final AppIconPainter painter = AppIconPainter(kind: kind, color: color);

      expect(painter.kind, kind);
      expect(painter.color, color);
    }
  });

  test('test_app_icon_painter_constructor_property_equal_inputs_need_no_'
      'repaint', () {
    final Random random = seededRandom(90702);

    for (int i = 0; i < propertyIterations; i += 1) {
      final AppIconKind kind = pickOne(random, AppIconKind.values);
      final Color color = _randomColor(random);

      final AppIconPainter first = AppIconPainter(kind: kind, color: color);
      final AppIconPainter second = AppIconPainter(kind: kind, color: color);

      expect(first.shouldRepaint(second), isFalse);
      expect(second.shouldRepaint(first), isFalse);
    }
  });

  test('test_app_icon_painter_constructor_property_paints_the_kind_it_was_'
      'given', () {
    final Random random = seededRandom(90703);

    for (int i = 0; i < propertyIterations; i += 1) {
      final _PaintedIcon painted = _paintRandomIcon(random);

      final List<String> expectedShapes = <String>[];
      for (final IconShape shape in painted.kind.shapes) {
        final String geometry = describePathGeometry(
          buildIconShapePath(shape),
        );
        if (isFilledShape(shape)) {
          expectedShapes.add(geometry);
        }
        expectedShapes.add(geometry);
      }
      expect(
        _describeShapes(painted.canvas),
        expectedShapes,
        reason: painted.kind.name,
      );
    }
  });

  test('test_app_icon_painter_paint_property_one_stroked_path_per_shape', () {
    final Random random = seededRandom(90704);

    for (int i = 0; i < propertyIterations; i += 1) {
      final _PaintedIcon painted = _paintRandomIcon(random);
      final AppIconKind kind = painted.kind;

      final List<Paint> strokes = <Paint>[
        for (final Paint paint in painted.canvas.paints)
          if (paint.style == PaintingStyle.stroke) paint,
      ];
      final int filledCount = kind.shapes.where(isFilledShape).length;

      expect(strokes.length, kind.shapes.length, reason: kind.name);
      expect(
        painted.canvas.paints.length - strokes.length,
        filledCount,
        reason: kind.name,
      );
      for (final Paint paint in painted.canvas.paints) {
        expect(paint.color.toARGB32(), painted.color.toARGB32());
      }
      for (int index = 0; index < strokes.length; index += 1) {
        final Paint paint = strokes[index];
        expect(
          paint.strokeWidth,
          closeTo(strokeWidthOf(kind.shapes[index]), _boundsTolerance),
        );
        expect(paint.strokeCap, StrokeCap.round);
        expect(paint.strokeJoin, StrokeJoin.round);
      }
    }
  });

  test('test_app_icon_painter_paint_property_scales_the_view_box_into_the_'
      'shortest_side', () {
    final Random random = seededRandom(90705);

    for (int i = 0; i < propertyIterations; i += 1) {
      final AppIconKind kind = pickOne(random, AppIconKind.values);
      final Size size = _randomSize(random);
      final AppIconPainter painter = AppIconPainter(
        kind: kind,
        color: _randomColor(random),
      );

      final RecordingCanvas canvas = _paintIcon(painter, size);

      final double scale = size.shortestSide / AppSizes.iconViewBox;
      expect(canvas.calls.first, 'save');
      expect(canvas.calls[1], 'scale');
      expect(canvas.calls.last, 'restore');
      expect(canvas.scales, <double>[scale]);
      for (final Path path in canvas.paths) {
        final Rect scaledBounds = measureDrawnBounds(path)
            .inflate(AppSizes.iconStroke / 2);
        expect(scaledBounds.left * scale, greaterThan(-_boundsTolerance));
        expect(scaledBounds.top * scale, greaterThan(-_boundsTolerance));
        final double farthestEdge = size.shortestSide + _boundsTolerance;
        expect(scaledBounds.right * scale, lessThan(farthestEdge));
        expect(scaledBounds.bottom * scale, lessThan(farthestEdge));
      }
    }
  });

  test('test_app_icon_painter_paint_property_geometry_ignores_color_and_'
      'size', () {
    final Random random = seededRandom(90706);
    final PictureRecorder recorder = PictureRecorder();
    final Canvas realCanvas = Canvas(recorder);

    for (int i = 0; i < propertyIterations; i += 1) {
      final AppIconKind kind = pickOne(random, AppIconKind.values);
      final AppIconPainter first = AppIconPainter(
        kind: kind,
        color: _randomColor(random),
      );
      final AppIconPainter second = AppIconPainter(
        kind: kind,
        color: _randomColor(random),
      );

      final RecordingCanvas firstCanvas = _paintIcon(
        first,
        _randomSize(random),
      );
      final RecordingCanvas secondCanvas = _paintIcon(
        second,
        _randomSize(random),
      );
      second.paint(realCanvas, _randomSize(random));

      expect(_describeShapes(secondCanvas), _describeShapes(firstCanvas));
    }
    recorder.endRecording().dispose();
  });

  test('test_should_repaint_property_any_color_change_repaints', () {
    final Random random = seededRandom(90707);

    for (int i = 0; i < propertyIterations; i += 1) {
      final AppIconKind kind = pickOne(random, AppIconKind.values);
      final Color color = _randomColor(random);
      final Color otherColor = _randomColor(random);
      final AppIconPainter painter = AppIconPainter(kind: kind, color: color);
      final AppIconPainter recolored = AppIconPainter(
        kind: kind,
        color: otherColor,
      );

      expect(painter.shouldRepaint(recolored), color != otherColor);
    }
  });

  test('test_should_repaint_property_is_symmetric', () {
    final Random random = seededRandom(90708);
    final List<Color> colors = <Color>[
      _randomColor(random),
      _randomColor(random),
    ];

    for (int i = 0; i < propertyIterations; i += 1) {
      final AppIconPainter first = AppIconPainter(
        kind: pickOne(random, AppIconKind.values),
        color: pickOne(random, colors),
      );
      final AppIconPainter second = AppIconPainter(
        kind: pickOne(random, AppIconKind.values),
        color: pickOne(random, colors),
      );

      expect(first.shouldRepaint(second), second.shouldRepaint(first));
    }
  });

  test('test_build_icon_shape_path_property_rectangles_fill_their_box', () {
    final Random random = seededRandom(90709);

    for (int i = 0; i < propertyIterations; i += 1) {
      final double width = 1 + random.nextDouble() * _largestSide;
      final double height = 1 + random.nextDouble() * _largestSide;
      final IconRectangleShape shape = IconRectangleShape(
        left: randomGridNumber(random),
        top: randomGridNumber(random),
        width: width,
        height: height,
        cornerRadius: random.nextDouble() * min(width, height) / 2,
      );

      final Rect bounds = buildIconShapePath(shape).getBounds();

      final Rect expected = Rect.fromLTWH(
        shape.left,
        shape.top,
        width,
        height,
      );
      expect(bounds.left, closeTo(expected.left, _boundsTolerance));
      expect(bounds.top, closeTo(expected.top, _boundsTolerance));
      expect(bounds.right, closeTo(expected.right, _boundsTolerance));
      expect(bounds.bottom, closeTo(expected.bottom, _boundsTolerance));
    }
  });

  test('test_build_icon_shape_path_property_path_shapes_parse_their_'
      'data', () {
    final Random random = seededRandom(90710);

    for (int i = 0; i < propertyIterations; i += 1) {
      final String pathData = spellIconPath(
        random,
        randomIconPathCommands(random),
        relativity: IconPathRelativity.mixed,
        letters: IconPathLetters.implicitRepeats,
      );

      final Path built = buildIconShapePath(IconPathShape(pathData));

      expect(
        describePathGeometry(built),
        describePathGeometry(parseIconPath(pathData)),
      );
    }
  });
}
