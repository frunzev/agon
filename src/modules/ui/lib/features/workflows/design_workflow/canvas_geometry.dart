import 'dart:ui';

import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/layout_density.dart';

abstract final class CanvasMetrics {
  static const double nodeWidth = 320;
  static const double nodeHeight = 100;
  static const double nodeHeightDense = 94;
  static const double arrowGap = AppBorders.thin;
  static const double arrowLength = AppSpacing.space2;
  static const double endMarginHorizontal = AppSpacing.space2;
  static const double endMarginVertical = AppSpacing.space4;

  static double nodeHeightFor(LayoutDensity layoutDensity) {
    if (layoutDensity.isTouch) {
      return nodeHeight;
    }
    return nodeHeightDense;
  }
}

sealed class EdgeRoute {
  const EdgeRoute();
}

final class EdgeCurve extends EdgeRoute {
  const EdgeCurve({
    required this.start,
    required this.controlStart,
    required this.controlEnd,
    required this.end,
  });

  final Offset start;
  final Offset controlStart;
  final Offset controlEnd;
  final Offset end;
}

final class LoopRoute extends EdgeRoute {
  const LoopRoute({required this.corners, required this.labelArea});

  final List<Offset> corners;
  final Rect labelArea;
}

Rect findNodeRect(CanvasPosition position, {required double nodeHeight}) {
  return Rect.fromLTWH(
    position.horizontal,
    position.vertical,
    CanvasMetrics.nodeWidth,
    nodeHeight,
  );
}

Size measureCanvas(Rect diagramBounds) {
  return Size(
    diagramBounds.right + CanvasMetrics.endMarginHorizontal,
    diagramBounds.bottom + CanvasMetrics.endMarginVertical,
  );
}

Rect findNodesBounds(
  List<CanvasPosition> positions, {
  required double nodeHeight,
}) {
  Rect? bounds;

  for (final CanvasPosition position in positions) {
    final Rect node = findNodeRect(position, nodeHeight: nodeHeight);
    bounds = bounds == null ? node : bounds.expandToInclude(node);
  }

  return bounds ?? Rect.zero;
}

EdgeCurve connectPoints({required Offset start, required Offset end}) {
  final double middle = (start.dy + end.dy) / 2;

  return EdgeCurve(
    start: start,
    controlStart: Offset(start.dx, middle),
    controlEnd: Offset(end.dx, middle),
    end: end,
  );
}
