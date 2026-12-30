import 'dart:ui';

import 'package:agent_orchestration/features/workflows/design_workflow/canvas_view.dart';

extension CanvasViewportPoints on CanvasView {
  Offset findViewportPoint(Offset canvasPoint) {
    return canvasPoint * scale + offset;
  }
}
