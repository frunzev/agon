import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:flutter/material.dart';

class RingedFieldBorder extends OutlineInputBorder {
  const RingedFieldBorder({
    required this.ringColor,
    required super.borderRadius,
    required super.borderSide,
  }) : super(gapPadding: 0);

  final Color ringColor;

  @override
  ShapeBorder lerpFrom(ShapeBorder? a, double t) => this;

  @override
  void paint(
    Canvas canvas,
    Rect rect, {
    double? gapStart,
    double gapExtent = 0,
    double gapPercentage = 0,
    TextDirection? textDirection,
  }) {
    final Paint ringPaint = Paint()
      ..style = PaintingStyle.stroke
      ..strokeWidth = AppBorders.fieldRing
      ..color = ringColor;
    final RRect ring = borderRadius
        .toRRect(rect)
        .inflate(AppBorders.fieldRing / 2);
    canvas.drawRRect(ring, ringPaint);

    super.paint(canvas, rect, textDirection: textDirection);
  }

  @override
  bool operator ==(Object other) {
    return other is RingedFieldBorder &&
        super == other &&
        other.ringColor == ringColor;
  }

  @override
  int get hashCode => Object.hash(super.hashCode, ringColor);
}
