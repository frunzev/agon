import 'dart:ui';

typedef DashPattern = ({double dashLength, double gapLength});

void paintDashedLine(
  Canvas canvas,
  Path path,
  Paint stroke,
  DashPattern pattern,
) {
  for (final PathMetric metric in path.computeMetrics()) {
    double distance = 0;
    while (distance < metric.length) {
      final Path dash = metric.extractPath(
        distance,
        distance + pattern.dashLength,
      );
      canvas.drawPath(dash, stroke);
      distance += pattern.dashLength + pattern.gapLength;
    }
  }
}
