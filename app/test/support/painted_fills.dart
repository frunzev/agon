import 'package:flutter/rendering.dart';
import 'package:flutter_test/flutter_test.dart';

int countPaintedFills(RenderObject painted, Color fill) {
  final TestRecordingCanvas canvas = TestRecordingCanvas();
  painted.paint(TestRecordingPaintingContext(canvas), Offset.zero);

  int count = 0;
  for (final RecordedInvocation recorded in canvas.invocations) {
    for (final Object? argument in recorded.invocation.positionalArguments) {
      if (argument is Paint && argument.color.toARGB32() == fill.toARGB32()) {
        count += 1;
      }
    }
  }
  return count;
}
