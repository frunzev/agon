import 'package:flutter/gestures.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/screens/workflow_builder.dart';

import '../../support/builder_harness.dart';
import '../../support/app_harness.dart';

const String movedStepName = 'review';
const Offset screenDrag = Offset(60, 40);
const double pixelTolerance = 1;
const double scaleTolerance = 0.01;

double readCanvasScale(WidgetTester tester) {
  final Rect box = tester.getRect(findDiagramNode(movedStepName));
  return box.width / CanvasMetrics.nodeWidth;
}

Future<void> clickZoomButton(
  WidgetTester tester,
  String label, {
  required int clicks,
}) async {
  for (int i = 0; i < clicks; i += 1) {
    await tester.tap(find.text(label));
    await tester.pump();
  }
  await pumpFrames(tester);
}

Future<void> scrollWheelAt(
  WidgetTester tester, {
  required Offset location,
  required Offset scrollDelta,
}) async {
  final TestPointer mouse = TestPointer(1, PointerDeviceKind.mouse);
  await tester.sendEventToBinding(mouse.hover(location));
  await tester.sendEventToBinding(mouse.scroll(scrollDelta));
  await pumpFrames(tester);
}

void expectSamePoint(Offset actual, Offset expected) {
  expect(actual.dx, closeTo(expected.dx, pixelTolerance));
  expect(actual.dy, closeTo(expected.dy, pixelTolerance));
}

Future<AppDependencies> openZoomBuilder(WidgetTester tester, Size size) async {
  final AppDependencies dependencies = buildGalleryDependencies();
  await openPipelineBuilder(tester, size: size, dependencies: dependencies);
  return dependencies;
}
