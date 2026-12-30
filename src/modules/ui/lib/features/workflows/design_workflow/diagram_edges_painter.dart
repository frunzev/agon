import 'package:agent_orchestration/features/workflows/design_workflow/canvas_geometry.dart';
import 'package:agent_orchestration/features/workflows/design_workflow/dashed_line.dart';
import 'package:agent_orchestration/features/workflows/design_workflow/diagram_edges.dart';
import 'package:agent_orchestration/features/workflows/design_workflow/edge_paths.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:flutter/widgets.dart';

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
