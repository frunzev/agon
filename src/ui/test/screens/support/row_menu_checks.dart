import 'package:flutter_test/flutter_test.dart';

import '../../support/item_menus.dart';

Future<void> chooseOnRow(
  WidgetTester tester, {
  required Finder rowTarget,
  required String label,
}) async {
  await rightClick(tester, rowTarget);
  await chooseMenuEntry(tester, label);
}

typedef ItemTitle<Item> = String Function(Item item);

List<Item> listUniquelyTitled<Item>(
  List<Item> items, {
  required ItemTitle<Item> titleOf,
}) {
  final Map<String, int> titleCounts = <String, int>{};
  for (final Item item in items) {
    final String title = titleOf(item);
    titleCounts[title] = (titleCounts[title] ?? 0) + 1;
  }

  return <Item>[
    for (final Item item in items)
      if (titleCounts[titleOf(item)] == 1) item,
  ];
}
