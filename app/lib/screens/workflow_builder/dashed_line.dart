import 'dart:ui';

import 'package:agent_orchestration/theme/app_spacing.dart';

const double _dashLength = AppSpacing.space2;
const double _dashGap = AppSpacing.space1;

void paintDashedLine(Canvas canvas, Path path, Paint stroke) {
  for (final PathMetric metric in path.computeMetrics()) {
    double distance = 0;
    while (distance < metric.length) {
      final Path dash = metric.extractPath(distance, distance + _dashLength);
      canvas.drawPath(dash, stroke);
      distance += _dashLength + _dashGap;
    }
  }
}
