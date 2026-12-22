import 'dart:math';

import 'package:agent_orchestration/screens/workflow_builder.dart';

import 'random_canvas_points.dart';

EdgeCurve randomCubicCurve(Random random, {required double reach}) {
  return EdgeCurve(
    start: randomCanvasPoint(random, reach: reach),
    controlStart: randomCanvasPoint(random, reach: reach),
    controlEnd: randomCanvasPoint(random, reach: reach),
    end: randomCanvasPoint(random, reach: reach),
  );
}
