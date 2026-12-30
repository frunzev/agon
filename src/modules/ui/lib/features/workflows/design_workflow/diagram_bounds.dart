import 'dart:ui';

import 'package:agent_orchestration/features/workflows/design_workflow/canvas_geometry.dart';
import 'package:agent_orchestration/features/workflows/design_workflow/diagram_edges.dart';
import 'package:agent_orchestration/features/workflows/design_workflow/edge_label.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';

Rect _includeCurveLabel(Rect bounds, EdgeRoute curve, String? label) {
  if (label == null) {
    return bounds;
  }

  final Size labelSize = measureEdgeLabel(label);
  final Rect labelArea = Rect.fromCenter(
    center: findLabelCentre(curve),
    width: labelSize.width,
    height: labelSize.height,
  );
  return bounds.expandToInclude(labelArea);
}

Rect findDiagramBounds({
  required List<CanvasPosition> positions,
  required List<DiagramEdge> edges,
  required double nodeHeight,
}) {
  Rect bounds = findNodesBounds(positions, nodeHeight: nodeHeight);

  for (final DiagramEdge edge in edges) {
    final EdgeRoute route = edge.route;
    if (route is! LoopRoute) {
      bounds = _includeCurveLabel(bounds, route, edge.label);
      continue;
    }
    bounds = bounds.expandToInclude(route.labelArea);
    for (final Offset corner in route.corners) {
      bounds = bounds.expandToInclude(Rect.fromPoints(corner, corner));
    }
  }

  return bounds;
}
