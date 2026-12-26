import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/screens/workflow_builder/dashed_line.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';

class DashedOutlinePainter extends CustomPainter {
  const DashedOutlinePainter({required this.color});

  final Color color;

  @override
  void paint(Canvas canvas, Size size) {
    final Paint stroke = Paint();
    stroke.color = color;
    stroke.style = PaintingStyle.stroke;
    stroke.strokeWidth = AppBorders.thin;

    final RRect outline = RRect.fromRectAndRadius(
      Offset.zero & size,
      const Radius.circular(AppRadii.panel),
    );
    paintDashedLine(canvas, Path()..addRRect(outline), stroke);
  }

  @override
  bool shouldRepaint(DashedOutlinePainter oldDelegate) {
    return oldDelegate.color != color;
  }
}
