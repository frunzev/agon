import 'package:flutter/gestures.dart';
import 'package:flutter/material.dart';
import 'package:flutter/rendering.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/theme/app_colors.dart';

import 'app_harness.dart';

const int mouseDevice = 1;

MouseCursor? readMouseCursor() {
  return RendererBinding.instance.mouseTracker.debugDeviceActiveCursor(
    mouseDevice,
  );
}

Future<TestGesture> hoverMouseAt(WidgetTester tester, Offset location) async {
  final TestGesture mouse = await tester.createGesture(
    kind: PointerDeviceKind.mouse,
    pointer: mouseDevice,
  );
  await mouse.addPointer(location: location);
  await mouse.moveTo(location);
  await tester.pump();
  return mouse;
}

Future<MouseCursor?> readCursorOver(
  WidgetTester tester,
  Offset location,
) async {
  final TestGesture mouse = await hoverMouseAt(tester, location);
  final MouseCursor? hoveredCursor = readMouseCursor();

  await mouse.removePointer();
  await tester.pump();
  return hoveredCursor;
}

PaintPattern paintsHoverHighlight() {
  return paints..rect(color: AppColors.sunken);
}

RenderObject findInkLayer(WidgetTester tester, Finder target) {
  final MaterialInkController inkController = Material.of(
    tester.element(target),
  );
  return inkController as RenderObject;
}

Future<TestGesture> hoverOver(WidgetTester tester, Finder target) async {
  final TestGesture mouse = await hoverMouseAt(
    tester,
    tester.getCenter(target),
  );
  await pumpFrames(tester);
  return mouse;
}

Future<void> leaveHover(WidgetTester tester, TestGesture mouse) async {
  await mouse.moveTo(Offset.zero);
  await pumpFrames(tester);
  await mouse.removePointer();
  await pumpFrames(tester);
}
