import 'package:flutter/gestures.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/data/models/workflow_draft.dart';
import 'package:agent_orchestration/screens/workflow_builder.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';

import '../../support/app_harness.dart';
import '../../support/builder_harness.dart';
import 'canvas_zoom_scene.dart';

const Offset _wheelTowardsYou = Offset(0, 120);
const Offset _wheelAwayFromYou = Offset(0, -120);
const Offset _trackpadPan = Offset(-30, -50);
const double _pinchScale = 1.5;
const int _clicksPastEitherLimit = 12;
const double _wheelClicksToZoomOut = 4;
const double _oneStepLarger = 1 + CanvasZoom.buttonStep;
const Duration _draftStep = Duration(milliseconds: 700);
const int _stepsBeforePlanArrives = 4;
const int _stepsUntilDraftFinishes = 8;
const WorkflowDraftingRoute _draftingRoute = WorkflowDraftingRoute(
  WorkflowDraft(description: 'Plan, build and review, then ship.'),
);

void main() {
  testWidgets('plain wheel scroll moves the diagram and keeps its size', (
    WidgetTester tester,
  ) async {
    await openZoomBuilder(tester, tallDesktopSize);
    final Offset centre = tester.getCenter(findDiagramNode(movedStepName));

    await scrollWheelAt(
      tester,
      location: centre,
      scrollDelta: _wheelTowardsYou,
    );

    expect(readCanvasScale(tester), 1);
    expectSamePoint(
      tester.getCenter(findDiagramNode(movedStepName)),
      centre - _wheelTowardsYou,
    );
  });

  for (final LogicalKeyboardKey modifier in <LogicalKeyboardKey>[
    LogicalKeyboardKey.controlLeft,
    LogicalKeyboardKey.metaLeft,
  ]) {
    testWidgets('${modifier.keyLabel} and the wheel zoom around the pointer', (
      WidgetTester tester,
    ) async {
      await openZoomBuilder(tester, tallDesktopSize);
      final Offset centre = tester.getCenter(findDiagramNode(movedStepName));

      await tester.sendKeyDownEvent(modifier);
      await scrollWheelAt(
        tester,
        location: centre,
        scrollDelta: _wheelAwayFromYou,
      );
      final double zoomedIn = readCanvasScale(tester);
      await scrollWheelAt(
        tester,
        location: centre,
        scrollDelta: _wheelTowardsYou * _wheelClicksToZoomOut,
      );
      await tester.sendKeyUpEvent(modifier);

      expect(zoomedIn, greaterThan(1));
      expect(readCanvasScale(tester), lessThan(1));
      expectSamePoint(
        tester.getCenter(findDiagramNode(movedStepName)),
        centre,
      );
    });
  }

  testWidgets('a trackpad pinch zooms around the pointer, two fingers pan', (
    WidgetTester tester,
  ) async {
    final AppDependencies dependencies = await openZoomBuilder(
      tester,
      tallDesktopSize,
    );
    final Workflow before = readPipeline(dependencies);
    final Offset centre = tester.getCenter(findDiagramNode(movedStepName));
    final TestGesture trackpad = await tester.createGesture(
      kind: PointerDeviceKind.trackpad,
    );

    await trackpad.panZoomStart(centre);
    await trackpad.panZoomUpdate(centre, scale: _pinchScale);
    await trackpad.panZoomEnd();
    await pumpFrames(tester);
    expect(readCanvasScale(tester), closeTo(_pinchScale, scaleTolerance));
    expectSamePoint(tester.getCenter(findDiagramNode(movedStepName)), centre);

    await trackpad.panZoomStart(centre);
    await trackpad.panZoomUpdate(centre, pan: _trackpadPan);
    await trackpad.panZoomEnd();
    await pumpFrames(tester);
    expect(readCanvasScale(tester), closeTo(_pinchScale, scaleTolerance));
    expectSamePoint(
      tester.getCenter(findDiagramNode(movedStepName)),
      centre + _trackpadPan,
    );
    expect(readPipeline(dependencies), before);
  });

  testWidgets('the zoom buttons step the size and stop at the limits', (
    WidgetTester tester,
  ) async {
    await openZoomBuilder(tester, tallDesktopSize);

    await clickZoomButton(tester, zoomInLabel, clicks: 1);
    expect(readCanvasScale(tester), closeTo(_oneStepLarger, scaleTolerance));

    await clickZoomButton(tester, zoomInLabel, clicks: _clicksPastEitherLimit);
    expect(
      readCanvasScale(tester),
      closeTo(CanvasZoom.largestScale, scaleTolerance),
    );

    await clickZoomButton(
      tester,
      zoomOutLabel,
      clicks: _clicksPastEitherLimit,
    );
    expect(
      readCanvasScale(tester),
      closeTo(CanvasZoom.smallestScale, scaleTolerance),
    );
  });

  testWidgets('Fit shows every box inside the canvas', (
    WidgetTester tester,
  ) async {
    await openZoomBuilder(tester, desktopSize);
    await clickZoomButton(tester, zoomInLabel, clicks: _clicksPastEitherLimit);

    await clickZoomButton(tester, fitLabel, clicks: 1);

    final Rect canvas = tester.getRect(find.byType(CanvasFrame));
    final Finder boxes = find.byType(AgentNodeBox);
    expect(boxes, findsWidgets);
    for (int i = 0; i < boxes.evaluate().length; i += 1) {
      final Rect box = tester.getRect(boxes.at(i));
      expect(canvas.contains(box.topLeft), true);
      expect(canvas.contains(box.bottomRight), true);
    }
    expect(
      readCanvasScale(tester),
      lessThanOrEqualTo(CanvasZoom.largestFitScale),
    );
  });

  testWidgets('the drafting diagram zooms and pans like the builder', (
    WidgetTester tester,
  ) async {
    final AppNavigation navigation = await pumpApp(
      tester,
      size: desktopSize,
      route: workflowsSectionRoute,
      dependencies: buildGalleryDependencies(),
    );
    navigation.openRoute(_draftingRoute);
    await tester.pump();
    await tester.pump(_draftStep * _stepsBeforePlanArrives);
    await tester.pump();
    final double actualWidth = tester.getRect(findDiagramNode('plan')).width;

    await tester.tap(find.text(zoomInLabel));
    await tester.pump();

    final double zoomedWidth = tester.getRect(findDiagramNode('plan')).width;
    expect(zoomedWidth, closeTo(actualWidth * _oneStepLarger, scaleTolerance));

    final Offset planCentre = tester.getCenter(findDiagramNode('plan'));
    await tester.dragFrom(planCentre, screenDrag);
    await tester.pump();
    expectSamePoint(
      tester.getCenter(findDiagramNode('plan')),
      planCentre + screenDrag,
    );
    await tester.pump(_draftStep * _stepsUntilDraftFinishes);
    await pumpFrames(tester);
  });
}
