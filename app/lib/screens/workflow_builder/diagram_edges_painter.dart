import 'dart:ui';

import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/screens/workflow_builder.dart';
import 'package:agent_orchestration/theme/app_colors.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';

const double _dashLength = AppSpacing.space2;
const double _dashGap = AppSpacing.space1;

class DiagramEdgesPainter extends CustomPainter {
  const DiagramEdgesPainter({required this.edges});

  final List<DiagramEdge> edges;

  @override
  void paint(Canvas canvas, Size size) {
    for (final DiagramEdge edge in edges) {
      _paintEdge(canvas, edge.route, edge.line);
    }
  }

  void _paintEdge(Canvas canvas, EdgeRoute route, EdgeLine line) {
    final Paint stroke = Paint();
    stroke.color = AppColors.lineStrong;
    stroke.style = PaintingStyle.stroke;
    stroke.strokeWidth = AppBorders.selected;

    final Path path = buildEdgePath(route);
    switch (line) {
      case EdgeLine.solid:
        canvas.drawPath(path, stroke);
      case EdgeLine.dashed:
        _paintDashes(canvas, path, stroke);
    }

    final Paint fill = Paint();
    fill.color = AppColors.lineStrong;
    canvas.drawPath(buildArrowhead(route), fill);
  }

  void _paintDashes(Canvas canvas, Path path, Paint stroke) {
    for (final PathMetric metric in path.computeMetrics()) {
      double distance = 0;
      while (distance < metric.length) {
        final Path dash = metric.extractPath(distance, distance + _dashLength);
        canvas.drawPath(dash, stroke);
        distance += _dashLength + _dashGap;
      }
    }
  }

  @override
  bool shouldRepaint(DiagramEdgesPainter oldDelegate) {
    return oldDelegate.edges != edges;
  }
}
