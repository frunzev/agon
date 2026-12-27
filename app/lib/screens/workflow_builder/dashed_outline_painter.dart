import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/screens/workflow_builder/dashed_line.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';

const DashPattern _shortDashes = (dashLength: 3, gapLength: 3);

class DashedOutlinePainter extends CustomPainter {
  const DashedOutlinePainter({required this.color});

  final Color color;

  @override
  void paint(Canvas canvas, Size size) {
    final Paint stroke = Paint();
    stroke.color = color;
    stroke.style = PaintingStyle.stroke;
    stroke.strokeWidth = AppBorders.thin;

    final RRect box = RRect.fromRectAndRadius(
      Offset.zero & size,
      const Radius.circular(AppRadii.panel),
    );
    final RRect edge = box.deflate(AppBorders.thin / 2);
    paintDashedLine(canvas, Path()..addRRect(edge), stroke, _shortDashes);
  }

  @override
  bool shouldRepaint(DashedOutlinePainter oldDelegate) {
    return oldDelegate.color != color;
  }
}
