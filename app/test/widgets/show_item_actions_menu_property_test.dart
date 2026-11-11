import 'dart:math';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/widgets/lists/item_action.dart';
import 'package:agent_orchestration/widgets/lists/item_actions_menu.dart';

import '../support/app_harness.dart';
import '../support/item_menus.dart';
import '../support/menu_target_harness.dart';
import '../support/random_inputs.dart';
import '../support/widget_harness.dart';

void main() {
  testWidgets(
    'test_show_item_actions_menu_property_choosing_runs_only_that_action_'
    'once',
    (WidgetTester tester) async {
      final Random random = seededRandom(93105);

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
          platform: desktopPlatform,
        );
        final ItemAction chosen = pickOne(random, actions);

        await rightClickAt(tester, randomPointInMenuTarget(tester, random));
        await chooseMenuEntry(tester, chosen.label);

        expect(choices, <String>[chosen.label]);
        expect(findMenuEntries(), findsNothing);
      }
    },
  );

  testWidgets(
    'test_show_item_actions_menu_property_dismissing_runs_no_action',
    (WidgetTester tester) async {
      final Random random = seededRandom(93106);

      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final RecordedChoices choices = <String>[];
        await pumpMenuTarget(
          tester,
          actions: buildRandomActions(random, choices, leastCount: 1),
          platform: desktopPlatform,
        );

        await rightClickAt(tester, randomPointInMenuTarget(tester, random));
        await dismissMenu(tester);

        expect(findMenuEntries(), findsNothing);
        expect(choices, isEmpty);
      }
    },
  );

  testWidgets(
    'test_show_item_actions_menu_property_opens_at_the_pointer_inside_'
    'the_window',
    (WidgetTester tester) async {
      final Random random = seededRandom(93107);

      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final RecordedChoices choices = <String>[];
        await pumpMenuTarget(
          tester,
          actions: buildRandomActions(random, choices, leastCount: 1),
          platform: desktopPlatform,
        );
        final Offset point = randomPointInMenuTarget(tester, random);

        await rightClickAt(tester, point);

        final Rect menu = readMenuRect(tester);
        final Rect window = Offset.zero & desktopSize;
        expect(menu.inflate(menuEdgeTolerance).contains(point), isTrue);
        expect(
          window.inflate(menuEdgeTolerance).contains(menu.topLeft),
          isTrue,
        );
        expect(
          window.inflate(menuEdgeTolerance).contains(menu.bottomRight),
          isTrue,
        );
      }
    },
  );

  testWidgets('test_show_item_actions_menu_property_refuses_an_empty_menu', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(93108);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      await pumpMenuTarget(
        tester,
        actions: const <ItemAction>[],
        platform: desktopPlatform,
      );

      await expectLater(
        showItemActionsMenu(
          context: tester.element(find.text(menuTargetLabel)),
          globalPosition: randomPointInMenuTarget(tester, random),
          actions: const <ItemAction>[],
        ),
        throwsArgumentError,
      );
      expect(findMenuEntries(), findsNothing);
    }
  });

  test('test_item_action_property_keeps_the_label_it_was_given', () {
    final Random random = seededRandom(93109);

    for (int i = 0; i < propertyIterations; i += 1) {
      final String label = randomText(random);
      final ItemAction action = ItemAction(label: label, onSelected: () {});
      expect(action.label, label);
    }
  });

  test('test_item_action_property_building_never_runs_the_action', () {
    final Random random = seededRandom(93110);

    for (int i = 0; i < propertyIterations; i += 1) {
      final RecordedChoices choices = <String>[];
      buildRandomActions(random, choices, leastCount: 0);
      expect(choices, isEmpty);
    }
  });

  test('test_item_action_property_each_action_runs_only_its_own_callback', () {
    final Random random = seededRandom(93111);

    for (int i = 0; i < propertyIterations; i += 1) {
      final RecordedChoices choices = <String>[];
      final List<ItemAction> actions = buildRandomActions(
        random,
        choices,
        leastCount: 1,
      );
      final ItemAction chosen = pickOne(random, actions);

      chosen.onSelected();

      expect(choices, <String>[chosen.label]);
    }
  });
}
