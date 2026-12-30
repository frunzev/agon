import 'dart:math';

import 'package:agent_orchestration/shared/widgets/lists/item_action.dart';
import 'package:agent_orchestration/shared/widgets/lists/item_actions_menu.dart';
import 'package:flutter/gestures.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import 'app_harness.dart';
import 'item_menus.dart';
import 'random_inputs.dart';
import 'widget_harness.dart';

const String menuTargetLabel = 'Right-click me';
const double _targetWidth = 600;
const double _targetHeight = 300;
const int _mostActions = 6;
const double menuEdgeTolerance = 1;

typedef RecordedChoices = List<String>;

ItemAction _buildRecordingAction(String label, RecordedChoices choices) {
  return ItemAction(label: label, onSelected: () => choices.add(label));
}

List<ItemAction> buildRandomActions(
  Random random,
  RecordedChoices choices, {
  required int leastCount,
}) {
  final int count = leastCount + random.nextInt(_mostActions - leastCount + 1);
  final List<ItemAction> actions = <ItemAction>[];

  for (int index = 0; index < count; index += 1) {
    final String label = 'Action $index ${randomWordPhrase(random)}'.trim();
    actions.add(_buildRecordingAction(label, choices));
  }
  return actions;
}

List<String> listActionLabels(List<ItemAction> actions) {
  final List<String> labels = <String>[];
  for (final ItemAction action in actions) {
    labels.add(action.label);
  }
  return labels;
}

Future<void> pumpMenuTarget(
  WidgetTester tester, {
  required List<ItemAction> actions,
  required TargetPlatform platform,
}) async {
  useViewSize(tester, desktopSize);
  await tester.pumpWidget(const SizedBox.shrink());
  await tester.pumpWidget(
    wrapInApp(
      Center(
        child: ItemActionsMenuRegion(
          actions: actions,
          child: const SizedBox(
            width: _targetWidth,
            height: _targetHeight,
            child: Text(menuTargetLabel),
          ),
        ),
      ),
      platform: platform,
    ),
  );
}

Offset randomPointInMenuTarget(WidgetTester tester, Random random) {
  final Rect target = tester.getRect(find.byType(ItemActionsMenuRegion));
  return Offset(
    target.left + random.nextDouble() * target.width,
    target.top + random.nextDouble() * target.height,
  );
}

Future<void> rightClickAt(WidgetTester tester, Offset point) async {
  await tester.tapAt(
    point,
    buttons: kSecondaryButton,
    kind: PointerDeviceKind.mouse,
  );
  await pumpFrames(tester);
}

Rect readMenuRect(WidgetTester tester) {
  final Finder menu = find
      .ancestor(of: findMenuEntries().first, matching: find.byType(Material))
      .first;
  return tester.getRect(menu);
}
