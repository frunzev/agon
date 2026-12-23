import 'dart:math';

import 'package:agent_orchestration/screens/workflow_builder.dart';
import 'package:flutter/gestures.dart';
import 'package:flutter/services.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import 'support/canvas_viewport_points.dart';
import 'support/random_canvas_points.dart';
import 'support/random_shown_canvas.dart';

const int _mostMoves = 6;
const int _mostPinches = 3;
const double _largestScroll = 300;
const double _pointMagnitude = _largestScroll * _mostMoves * 8;
const double _scaleTolerance = 1e-9;
const double _smallestPinch = 0.8;
const double _largestPinch = 1.2;
const List<LogicalKeyboardKey> _zoomKeys = <LogicalKeyboardKey>[
  LogicalKeyboardKey.controlLeft,
  LogicalKeyboardKey.controlRight,
  LogicalKeyboardKey.metaLeft,
  LogicalKeyboardKey.metaRight,
];

typedef _PointedPlace = ({Offset onScreen, Offset inViewport});

_PointedPlace _randomPlace(
  WidgetTester tester,
  Random random,
  ShownCanvas canvas,
) {
  final Offset corner = tester.getTopLeft(
    find.byType(ValueListenableBuilder<CanvasView>),
  );
  final Offset inViewport = Offset(
    canvas.viewport.width * (1 + random.nextDouble()) / 3,
    canvas.viewport.height * (1 + random.nextDouble()) / 3,
  );
  return (onScreen: corner + inViewport, inViewport: inViewport);
}

Future<void> _scrollWheel(
  WidgetTester tester, {
  required Offset place,
  required Offset scrollDelta,
}) async {
  final TestPointer mouse = TestPointer(1, PointerDeviceKind.mouse);
  await tester.sendEventToBinding(mouse.hover(place));
  await tester.sendEventToBinding(mouse.scroll(scrollDelta));
  await tester.pump();
}

double _randomPinchScale(Random random) {
  return randomWidth(random, least: _smallestPinch, most: _largestPinch);
}

void _expectSamePoint(Offset actual, Offset expected) {
  expectNearlySamePoint(actual, expected, magnitude: _pointMagnitude);
}

void main() {
  testWidgets('test_scroll_with_wheel_property_pans_against_the_wheel', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(117811);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ShownCanvas canvas = await pumpRandomCanvas(tester, random);
      Offset scrolled = Offset.zero;

      for (int j = 0; j <= random.nextInt(_mostMoves); j += 1) {
        final Offset scrollDelta = randomCanvasPoint(
          random,
          reach: _largestScroll,
        );
        await _scrollWheel(
          tester,
          place: _randomPlace(tester, random, canvas).onScreen,
          scrollDelta: scrollDelta,
        );
        scrolled += scrollDelta;
      }

      expect(canvas.view.value.scale, startingCanvasView.scale);
      _expectSamePoint(
        canvas.view.value.offset,
        startingCanvasView.offset - scrolled,
      );
    }
  });

  testWidgets('test_scroll_with_wheel_property_a_zoom_key_keeps_the_place_'
      'under_the_pointer', (WidgetTester tester) async {
    final Random random = seededRandom(117812);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ShownCanvas canvas = await pumpRandomCanvas(tester, random);
      final LogicalKeyboardKey zoomKey = pickOne(random, _zoomKeys);
      await tester.sendKeyDownEvent(zoomKey);

      for (int j = 0; j <= random.nextInt(_mostMoves); j += 1) {
        final _PointedPlace place = _randomPlace(tester, random, canvas);
        final Offset scrollDelta = randomCanvasPoint(
          random,
          reach: _largestScroll,
        );
        final CanvasView before = canvas.view.value;
        final Offset pointed = before.findCanvasPoint(place.inViewport);

        await _scrollWheel(
          tester,
          place: place.onScreen,
          scrollDelta: scrollDelta,
        );

        final CanvasView after = canvas.view.value;
        expect(
          after.scale,
          inInclusiveRange(CanvasZoom.smallestScale, CanvasZoom.largestScale),
        );
        final double zoomDirection = (after.scale - before.scale).sign;
        expect(zoomDirection, anyOf(0, -scrollDelta.dy.sign));
        _expectSamePoint(after.findViewportPoint(pointed), place.inViewport);
      }
      await tester.sendKeyUpEvent(zoomKey);
    }
  });

  testWidgets('test_continue_pinch_property_scale_follows_the_fingers', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(117813);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ShownCanvas canvas = await pumpRandomCanvas(tester, random);
      final _PointedPlace place = _randomPlace(tester, random, canvas);
      final Offset pointed = canvas.view.value.findCanvasPoint(
        place.inViewport,
      );
      double expectedScale = startingCanvasView.scale;

      for (int j = 0; j <= random.nextInt(_mostPinches); j += 1) {
        final TestGesture fingers = await tester.createGesture(
          kind: PointerDeviceKind.trackpad,
        );
        await fingers.panZoomStart(place.onScreen);
        await fingers.panZoomUpdate(
          place.onScreen,
          scale: _randomPinchScale(random),
        );
        final double lastScale = _randomPinchScale(random);
        await fingers.panZoomUpdate(place.onScreen, scale: lastScale);
        await fingers.panZoomEnd();
        expectedScale *= lastScale;
      }
      await tester.pump();

      final CanvasView view = canvas.view.value;
      expect(view.scale, closeTo(expectedScale, _scaleTolerance));
      _expectSamePoint(view.findViewportPoint(pointed), place.inViewport);
    }
  });

  testWidgets('test_continue_pinch_property_canvas_moves_with_the_fingers', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(117814);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ShownCanvas canvas = await pumpRandomCanvas(tester, random);
      final Offset place = _randomPlace(tester, random, canvas).onScreen;
      final TestGesture fingers = await tester.createGesture(
        kind: PointerDeviceKind.trackpad,
      );
      Offset pan = Offset.zero;

      await fingers.panZoomStart(place);
      for (int j = 0; j <= random.nextInt(_mostMoves); j += 1) {
        pan = randomCanvasPoint(random, reach: _largestScroll);
        await fingers.panZoomUpdate(place, pan: pan);
      }
      await fingers.panZoomEnd();
      await tester.pump();

      expect(canvas.view.value.scale, startingCanvasView.scale);
      _expectSamePoint(
        canvas.view.value.offset,
        startingCanvasView.offset + pan,
      );
    }
  });
}
