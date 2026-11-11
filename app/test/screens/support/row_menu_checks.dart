import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/screens/shared/delete_confirmation_dialog.dart';
import 'package:agent_orchestration/screens/shared/deletion_refusal_dialog.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';

import '../../support/item_menus.dart';
import '../shared/support/deletion_review_harness.dart';

const String deleteMenuLabel = 'Delete';

typedef RecordIdLister<RecordId> = List<RecordId> Function();

Future<void> chooseOnRow(
  WidgetTester tester, {
  required Finder rowTarget,
  required String label,
}) async {
  await rightClick(tester, rowTarget);
  await chooseMenuEntry(tester, label);
}

Future<void> expectMenuDeletionConfirmedFirst<RecordId>(
  WidgetTester tester, {
  required Finder rowTarget,
  required String confirmationTitle,
  required String confirmLabel,
  required RecordIdLister<RecordId> listIds,
  required RecordId deletedId,
  required AppNavigation navigation,
}) async {
  final List<RecordId> idsBefore = listIds();
  final List<AppRoute> routesBefore = navigation.routes;

  await chooseOnRow(tester, rowTarget: rowTarget, label: deleteMenuLabel);
  expect(find.byType(DeleteConfirmationDialog), findsOneWidget);
  expect(find.text(confirmationTitle), findsOneWidget);
  expect(listIds(), idsBefore);

  await tapAppButton(tester, confirmLabel);

  final bool isRefused = find
      .byType(DeletionRefusalDialog)
      .evaluate()
      .isNotEmpty;
  final List<RecordId> expectedIds = <RecordId>[
    for (final RecordId recordId in idsBefore)
      if (recordId != deletedId || isRefused) recordId,
  ];
  expect(listIds(), expectedIds);
  expect(navigation.routes, routesBefore);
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
