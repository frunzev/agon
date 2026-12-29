import 'dart:ui';

import 'package:agent_orchestration/screens/workflow_builder.dart';

extension CanvasViewportPoints on CanvasView {
  Offset findViewportPoint(Offset canvasPoint) {
    return canvasPoint * scale + offset;
  }
}
