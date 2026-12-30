import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:flutter/widgets.dart';

const double _dotSpacing = AppSpacing.space4;
const double _dotRadius = AppBorders.thin;

class CanvasFrame extends StatelessWidget {
  const CanvasFrame({required this.child, super.key});

  final Widget child;

  @override
  Widget build(BuildContext context) {
    return ClipRRect(
      borderRadius: BorderRadius.circular(AppRadii.panel),
      child: DecoratedBox(
        decoration: BoxDecoration(
          color: context.colors.sunken,
          border: Border.all(color: context.colors.line),
          borderRadius: BorderRadius.circular(AppRadii.panel),
        ),
        child: CustomPaint(
          painter: DotGridPainter(dotColor: context.colors.line),
          child: child,
        ),
      ),
    );
  }
}

class DotGridPainter extends CustomPainter {
  const DotGridPainter({required this.dotColor});

  final Color dotColor;

  @override
  void paint(Canvas canvas, Size size) {
    final Paint dotPaint = Paint();
    dotPaint.color = dotColor;

    for (double top = _dotSpacing / 2; top < size.height; top += _dotSpacing) {
      for (
        double left = _dotSpacing / 2;
        left < size.width;
        left += _dotSpacing
      ) {
        canvas.drawCircle(Offset(left, top), _dotRadius, dotPaint);
      }
    }
  }

  @override
  bool shouldRepaint(DotGridPainter oldDelegate) {
    return oldDelegate.dotColor != dotColor;
  }
}
