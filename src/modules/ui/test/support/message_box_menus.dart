import 'package:agent_orchestration/shared/widgets/forms/select_entry.dart';
import 'package:agent_orchestration/shared/widgets/forms/select_option_tile.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import 'app_harness.dart';

Future<void> openBoxMenu(
  WidgetTester tester, {
  required Finder box,
  required String menuLabel,
}) async {
  await tester.tap(
    find.descendant(of: box, matching: find.byTooltip(menuLabel)),
  );
  await pumpFrames(tester);
}

Finder findMenuOption(String optionLabel) {
  return find.ancestor(
    of: find.text(optionLabel),
    matching: find.byWidgetPredicate(
      (Widget widget) => widget is SelectOptionTile<Object?>,
    ),
  );
}

List<SelectOption<Object?>> readMenuOptions(WidgetTester tester) {
  final Finder tiles = find.byWidgetPredicate(
    (Widget widget) => widget is SelectOptionTile<Object?>,
  );
  return <SelectOption<Object?>>[
    for (final SelectOptionTile<Object?> tile
        in tester.widgetList<SelectOptionTile<Object?>>(tiles))
      tile.option,
  ];
}

List<String> listMenuOptions(WidgetTester tester) {
  return <String>[
    for (final SelectOption<Object?> option in readMenuOptions(tester))
      option.label,
  ];
}

Future<void> chooseMenuOption(WidgetTester tester, String optionLabel) async {
  await tester.ensureVisible(findMenuOption(optionLabel));
  await tester.tap(findMenuOption(optionLabel));
  await pumpFrames(tester);
}

Future<void> chooseInBox(
  WidgetTester tester, {
  required Finder box,
  required String menuLabel,
  required String optionLabel,
}) async {
  await openBoxMenu(tester, box: box, menuLabel: menuLabel);
  await chooseMenuOption(tester, optionLabel);
}
