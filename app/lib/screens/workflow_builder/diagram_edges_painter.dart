import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/screens/workflow_builder.dart';
import 'package:agent_orchestration/screens/workflow_builder/dashed_line.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';

const DashPattern _loopDashes = (
  dashLength: AppSpacing.space2,
  gapLength: AppSpacing.space1,
);

class DiagramEdgesPainter extends CustomPainter {
  const DiagramEdgesPainter({required this.edges, required this.color});

  final List<DiagramEdge> edges;
  final Color color;

  @override
  void paint(Canvas canvas, Size size) {
    for (final DiagramEdge edge in edges) {
      _paintEdge(canvas, edge.route, edge.line);
    }
  }

  void _paintEdge(Canvas canvas, EdgeRoute route, EdgeLine line) {
    final Paint stroke = Paint();
    stroke.color = color;
    stroke.style = PaintingStyle.stroke;
    stroke.strokeWidth = AppBorders.selected;

    final Path path = buildEdgePath(route);
    switch (line) {
      case EdgeLine.solid:
        canvas.drawPath(path, stroke);
      case EdgeLine.dashed:
        paintDashedLine(canvas, path, stroke, _loopDashes);
    }

    if (route is LoopRoute) {
      final Paint fill = Paint();
      fill.color = color;
      canvas.drawPath(buildArrowhead(route), fill);
    }
  }

  @override
  bool shouldRepaint(DiagramEdgesPainter oldDelegate) {
    return oldDelegate.edges != edges || oldDelegate.color != color;
  }
}
