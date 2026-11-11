import 'dart:math';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/screens/new_items/draft_with_agent_button.dart';
import 'package:agent_orchestration/screens/workflows/empty_workflow_canvas.dart';

import '../../support/random_inputs.dart';
import '../../support/widget_harness.dart';

const int _largestTapCount = 4;
const double _shortestCanvasHeight = 160;
const double _tallestCanvasHeight = 700;

final class _RecordedDrafting {
  int openCount = 0;

  void open() {
    openCount += 1;
  }
}

Future<void> _pumpCanvas(
  WidgetTester tester, {
  required Random random,
  required _RecordedDrafting drafting,
}) async {
  final double width = randomWidth(
    random,
    least: narrowestWidth,
    most: widestWidth,
  );
  final double height = randomWidth(
    random,
    least: _shortestCanvasHeight,
    most: _tallestCanvasHeight,
  );
  useViewSize(tester, Size(width, desktopHeight));
  await tester.pumpWidget(
    wrapInApp(
      SizedBox(
        width: width,
        height: height,
        child: EmptyWorkflowCanvas(onDraftingOpened: drafting.open),
      ),
      platform: platformMeantByWidth(width),
    ),
  );
  await tester.pump();
}

void main() {
  testWidgets('test_empty_workflow_canvas_build_property_offers_drafting', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(59101);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      await _pumpCanvas(tester, random: random, drafting: _RecordedDrafting());

      expect(find.text(emptyCanvasText), findsOneWidget);
      expect(find.byType(DraftWithAgentButton), findsOneWidget);
      expect(tester.takeException(), isNull, reason: 'round $i');
    }
  });

  testWidgets('test_empty_workflow_canvas_build_property_one_open_a_tap', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(59102);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _RecordedDrafting drafting = _RecordedDrafting();
      await _pumpCanvas(tester, random: random, drafting: drafting);
      final int tapCount = random.nextInt(_largestTapCount);

      for (int tap = 0; tap < tapCount; tap += 1) {
        await tester.ensureVisible(find.text(draftWithAgentLabel));
        await tester.tap(find.text(draftWithAgentLabel));
        await tester.pump();
      }

      expect(drafting.openCount, tapCount);
    }
  });

  testWidgets('test_empty_workflow_canvas_build_property_button_below_text', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(59103);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      await _pumpCanvas(tester, random: random, drafting: _RecordedDrafting());

      final Rect text = tester.getRect(find.text(emptyCanvasText));
      final Rect button = tester.getRect(find.byType(DraftWithAgentButton));
      expect(button.top, greaterThanOrEqualTo(text.bottom));
      expect(button.center.dx, closeTo(text.center.dx, 1));
    }
  });
}
