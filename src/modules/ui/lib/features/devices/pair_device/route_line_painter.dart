import 'package:agent_orchestration/shared/theme/app_colors.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:flutter/rendering.dart';

const double _endDotRadius = 2.8;
const double _endDotInset = AppSpacing.space1;
const double _dotSpacing = AppBorders.route * 2;

enum RoutePath {
  direct,
  broken;

  Color colorIn(AppColors colors) {
    return switch (this) {
      RoutePath.direct => colors.ink,
      RoutePath.broken => colors.danger,
    };
  }
}

final class RouteLinePainter extends CustomPainter {
  const RouteLinePainter({required this.path, required this.color});

  final RoutePath path;
  final Color color;

  @override
  void paint(Canvas canvas, Size size) {
    final double middle = size.height / 2;
    final Paint linePaint = Paint()
      ..color = color
      ..strokeWidth = AppBorders.route;
    final Paint dotPaint = Paint()..color = color;

    switch (path) {
      case RoutePath.direct:
        canvas.drawLine(
          Offset(0, middle),
          Offset(size.width, middle),
          linePaint,
        );
      case RoutePath.broken:
        _paintDots(canvas, size.width, middle, dotPaint);
    }

    canvas.drawCircle(Offset(_endDotInset, middle), _endDotRadius, dotPaint);
    canvas.drawCircle(
      Offset(size.width - _endDotInset, middle),
      _endDotRadius,
      dotPaint,
    );
  }

  void _paintDots(Canvas canvas, double width, double middle, Paint paint) {
    for (double center = 0; center <= width; center += _dotSpacing) {
      canvas.drawCircle(Offset(center, middle), AppBorders.route / 2, paint);
    }
  }

  @override
  bool shouldRepaint(RouteLinePainter oldDelegate) {
    return oldDelegate.path != path || oldDelegate.color != color;
  }
}
