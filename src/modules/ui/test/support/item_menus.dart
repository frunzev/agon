import 'package:agent_orchestration/shared/widgets/lists/item_action.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_row_data.dart';
import 'package:agent_orchestration/shared/widgets/lists/responsive_list.dart';
import 'package:flutter/gestures.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import 'app_harness.dart';

const Offset _insideCorner = Offset(2, 2);

Finder findMenuEntries() {
  return find.byType(PopupMenuItem<ItemAction>);
}

Finder findMenuEntry(String label) {
  return find.descendant(of: findMenuEntries(), matching: find.text(label));
}

double _readTop(Element element) {
  final RenderBox box = element.renderObject! as RenderBox;
  return box.localToGlobal(Offset.zero).dy;
}

String _readEntryLabel(Element entry) {
  final Finder texts = find.descendant(
    of: find.byWidget(entry.widget),
    matching: find.byType(Text),
  );
  final Text label = texts.evaluate().single.widget as Text;
  return label.data!;
}

int _compareTops(Element first, Element second) {
  return _readTop(first).compareTo(_readTop(second));
}

List<String> readMenuLabels() {
  final List<Element> entries = findMenuEntries().evaluate().toList();
  entries.sort(_compareTops);

  final List<String> labels = <String>[];
  for (final Element entry in entries) {
    labels.add(_readEntryLabel(entry));
  }
  return labels;
}

List<String> readActionLabels(ListRowData row) {
  final List<String> labels = <String>[];
  for (final ItemAction action in row.menuActions) {
    labels.add(action.label);
  }
  return labels;
}

Future<void> rightClick(WidgetTester tester, Finder target) async {
  await tester.ensureVisible(target);
  await tester.pump();
  final Offset pointInsideTarget = tester.getTopLeft(target) + _insideCorner;
  await tester.tapAt(
    pointInsideTarget,
    buttons: kSecondaryButton,
    kind: PointerDeviceKind.mouse,
  );
  await pumpFrames(tester);
}

Future<void> chooseMenuEntry(WidgetTester tester, String label) async {
  await tester.tap(findMenuEntry(label));
  await pumpFrames(tester);
}

Future<void> dismissMenu(WidgetTester tester) async {
  await tester.tapAt(Offset.zero);
  await pumpFrames(tester);
}

List<ListRowData> readListedRows(WidgetTester tester, Finder screen) {
  final Finder lists = find.descendant(
    of: screen,
    matching: find.byType(ResponsiveList),
  );

  final List<ListRowData> rows = <ListRowData>[];
  for (final ResponsiveList list in tester.widgetList<ResponsiveList>(lists)) {
    rows.addAll(list.rows);
  }
  return rows;
}

ListRowData findListedRow(
  WidgetTester tester, {
  required Finder screen,
  required LocalKey key,
}) {
  for (final ListRowData row in readListedRows(tester, screen)) {
    if (row.key == key) {
      return row;
    }
  }
  throw StateError('No listed row has the key $key');
}
