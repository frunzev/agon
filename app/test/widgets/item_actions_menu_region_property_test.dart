import 'dart:math';

import 'package:flutter/gestures.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/widgets/lists/item_action.dart';

import '../support/app_harness.dart';
import '../support/item_menus.dart';
import '../support/menu_target_harness.dart';
import '../support/random_inputs.dart';
import '../support/widget_harness.dart';

void main() {
  testWidgets('test_item_actions_menu_region_build_property_right_click_lists_'
      'actions_in_order', (WidgetTester tester) async {
    final Random random = seededRandom(93101);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final RecordedChoices choices = <String>[];
      final List<ItemAction> actions = buildRandomActions(
        random,
        choices,
        leastCount: 1,
      );
      await pumpMenuTarget(
        tester,
        actions: actions,
        platform: pickOne(random, <TargetPlatform>[
          desktopPlatform,
          phonePlatform,
        ]),
      );

      await rightClickAt(tester, randomPointInMenuTarget(tester, random));

      expect(readMenuLabels(), listActionLabels(actions));
      expect(choices, isEmpty);
    }
  });

  testWidgets(
    'test_item_actions_menu_region_build_property_primary_click_never_'
    'opens_a_menu',
    (WidgetTester tester) async {
      final Random random = seededRandom(93102);

      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final RecordedChoices choices = <String>[];
        await pumpMenuTarget(
          tester,
          actions: buildRandomActions(random, choices, leastCount: 1),
          platform: desktopPlatform,
        );

        await tester.tapAt(
          randomPointInMenuTarget(tester, random),
          kind: PointerDeviceKind.mouse,
        );
        await pumpFrames(tester);

        expect(findMenuEntries(), findsNothing);
        expect(choices, isEmpty);
      }
    },
  );

  testWidgets(
    'test_item_actions_menu_region_build_property_no_actions_never_open_'
    'a_menu',
    (WidgetTester tester) async {
      final Random random = seededRandom(93103);

      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        await pumpMenuTarget(
          tester,
          actions: const <ItemAction>[],
          platform: pickOne(random, <TargetPlatform>[
            desktopPlatform,
            phonePlatform,
          ]),
        );
        final Offset point = randomPointInMenuTarget(tester, random);

        await rightClickAt(tester, point);
        await tester.longPressAt(point);
        await pumpFrames(tester);

        expect(findMenuEntries(), findsNothing);
        expect(tester.takeException(), isNull);
      }
    },
  );

  testWidgets(
    'test_item_actions_menu_region_open_menu_at_property_long_press_lists_'
    'the_same_actions',
    (WidgetTester tester) async {
      final Random random = seededRandom(93104);

      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final RecordedChoices choices = <String>[];
        final List<ItemAction> actions = buildRandomActions(
          random,
          choices,
          leastCount: 1,
        );
        await pumpMenuTarget(
          tester,
          actions: actions,
          platform: phonePlatform,
        );

        await tester.longPressAt(randomPointInMenuTarget(tester, random));
        await pumpFrames(tester);

        expect(readMenuLabels(), listActionLabels(actions));
        expect(choices, isEmpty);
      }
    },
  );
}
