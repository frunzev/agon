import 'dart:math';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/icons/app_icon_kind.dart';
import 'package:agent_orchestration/screens/new_items/draft_with_agent_button.dart';
import 'package:agent_orchestration/widgets/app_button.dart';

import '../../support/random_inputs.dart';
import '../../support/widget_harness.dart';

const int _largestTapCount = 5;

final class _RecordedPresses {
  int count = 0;

  void press() {
    count += 1;
  }
}

Future<void> _pumpButton(
  WidgetTester tester, {
  required Random random,
  required _RecordedPresses presses,
}) async {
  final double width = randomWidth(
    random,
    least: narrowestWidth,
    most: widestWidth,
  );
  await pumpScrollableAtWidth(
    tester,
    width: width,
    child: Align(
      alignment: Alignment.centerLeft,
      child: DraftWithAgentButton(onPressed: presses.press),
    ),
  );
}

void main() {
  testWidgets('test_draft_with_agent_button_build_property_secondary_draft', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(59001);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      await _pumpButton(tester, random: random, presses: _RecordedPresses());

      final AppButton button = tester.widget(find.byType(AppButton));
      expect(button.label, draftWithAgentLabel);
      expect(button.tone, ButtonTone.secondary);
      expect(button.icon, AppIconKind.draft);
      expect(tester.takeException(), isNull);
    }
  });

  testWidgets('test_draft_with_agent_button_build_property_one_call_a_tap', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(59002);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _RecordedPresses presses = _RecordedPresses();
      await _pumpButton(tester, random: random, presses: presses);
      final int tapCount = random.nextInt(_largestTapCount);

      for (int tap = 0; tap < tapCount; tap += 1) {
        await tester.tap(find.text(draftWithAgentLabel));
        await tester.pump();
      }

      expect(presses.count, tapCount);
    }
  });

  testWidgets('test_draft_with_agent_button_build_property_label_fits', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(59003);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      await _pumpButton(tester, random: random, presses: _RecordedPresses());

      expect(find.text(draftWithAgentLabel), findsOneWidget);
      final Size buttonSize = tester.getSize(find.byType(AppButton));
      final Size labelSize = tester.getSize(find.text(draftWithAgentLabel));
      expect(labelSize.width, lessThanOrEqualTo(buttonSize.width));
      expect(tester.takeException(), isNull);
    }
  });
}
