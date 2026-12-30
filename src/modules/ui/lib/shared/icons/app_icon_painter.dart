import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/icons/icon_path_parser.dart';
import 'package:agent_orchestration/shared/icons/icon_shape.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:flutter/rendering.dart';

final class AppIconPainter extends CustomPainter {
  const AppIconPainter({
    required this.kind,
    required this.color,
    this.strokeWidth,
  });

  final AppIconKind kind;
  final Color color;
  final double? strokeWidth;

  @override
  void paint(Canvas canvas, Size size) {
    final double scale = size.shortestSide / AppSizes.iconViewBox;
    canvas
      ..save()
      ..scale(scale);
    for (final IconShape shape in kind.shapes) {
      _paintShape(canvas, shape);
    }
    canvas.restore();
  }

  void _paintShape(Canvas canvas, IconShape shape) {
    final Path path = buildIconShapePath(shape);
    final Paint strokePaint = Paint()
      ..color = color
      ..style = PaintingStyle.stroke
      ..strokeWidth = strokeWidth ?? _chooseStrokeWidth(shape)
      ..strokeCap = StrokeCap.round
      ..strokeJoin = StrokeJoin.round;

    if (shape is IconCircleShape && shape.fill == IconFill.filled) {
      canvas.drawPath(path, Paint()..color = color);
    }
    canvas.drawPath(path, strokePaint);
  }

  double _chooseStrokeWidth(IconShape shape) {
    return switch (shape) {
      IconPathShape(:final double strokeWidth) => strokeWidth,
      _ => AppSizes.iconStroke,
    };
  }

  @override
  bool shouldRepaint(AppIconPainter oldDelegate) {
    return oldDelegate.kind != kind ||
        oldDelegate.color != color ||
        oldDelegate.strokeWidth != strokeWidth;
  }
}

Path buildIconShapePath(IconShape shape) {
  switch (shape) {
    case IconPathShape(:final String pathData):
      return parseIconPath(pathData);
    case IconCircleShape():
      final Rect bounds = Rect.fromCircle(
        center: Offset(shape.centerHorizontal, shape.centerVertical),
        radius: shape.radius,
      );
      return Path()..addOval(bounds);
    case IconRectangleShape():
      final Rect bounds = Rect.fromLTWH(
        shape.left,
        shape.top,
        shape.width,
        shape.height,
      );
      final RRect rounded = RRect.fromRectAndRadius(
        bounds,
        Radius.circular(shape.cornerRadius),
      );
      return Path()..addRRect(rounded);
  }
}
