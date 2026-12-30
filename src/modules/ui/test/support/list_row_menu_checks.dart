import 'dart:math';

import 'package:agent_orchestration/shared/widgets/lists/item_action.dart';
import 'package:flutter/gestures.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import 'app_harness.dart';
import 'hovered_cursor.dart';
import 'item_menus.dart';
import 'random_inputs.dart';
import 'random_menu_rows.dart';

typedef _PickedMenuRow = ({RowEvents log, RandomMenuRow row});

typedef _PickedMenuRowCheck = Future<void> Function(
  WidgetTester tester,
  Random random,
  _PickedMenuRow picked,
);

Future<void> _checkOnPickedMenuRow(
  _PickedMenuRowCheck check,
  WidgetTester tester, {
  required Random random,
  required double width,
  required int leastActionCount,
}) async {
  final RowEvents log = <String>[];
  final List<RandomMenuRow> rows = buildRandomMenuRows(
    random,
    log,
    leastActionCount: leastActionCount,
  );
  await pumpMenuRows(tester, rows: rows, width: width);
  final RandomMenuRow picked = pickOne(random, rows);

  await check(tester, random, (log: log, row: picked));
}

Future<void> _expectRightClickListsActions(
  WidgetTester tester,
  Random random,
  _PickedMenuRow picked,
) async {
  final RandomMenuRow clicked = picked.row;

  await rightClick(tester, find.text(pickOne(random, clicked.cellTexts)));

  expect(readMenuLabels(), readActionLabels(clicked.data));
  expect(picked.log, isEmpty);
  await dismissMenu(tester);
}

Future<void> _expectChoiceActsOnRow(
  WidgetTester tester,
  Random random,
  _PickedMenuRow picked,
) async {
  final RandomMenuRow clicked = picked.row;
  final ItemAction chosen = pickOne(random, clicked.data.menuActions);

  await rightClick(tester, find.text(pickOne(random, clicked.cellTexts)));
  await chooseMenuEntry(tester, chosen.label);

  expect(picked.log, <String>[chosen.label]);
}

Future<void> _expectPrimaryClickTaps(
  WidgetTester tester,
  Random random,
  _PickedMenuRow picked,
) async {
  final RandomMenuRow clicked = picked.row;

  await tester.tap(find.text(clicked.title), kind: PointerDeviceKind.mouse);
  await pumpFrames(tester);

  expect(findMenuEntries(), findsNothing);
  expect(picked.log, <String>[if (clicked.opens) '${clicked.title} tap']);
}

Future<void> _expectHighlightWhileHovered(
  WidgetTester tester,
  Random random,
  _PickedMenuRow picked,
) async {
  final RandomMenuRow hovered = picked.row;
  final Finder title = find.text(hovered.title);
  final PaintPattern highlighted = paintsHoverHighlight();

  expect(findInkLayer(tester, title), isNot(highlighted));

  final TestGesture mouse = await hoverMouseAt(
    tester,
    tester.getCenter(title),
  );
  await pumpFrames(tester);
  expect(
    findInkLayer(tester, title),
    hovered.opens ? highlighted : isNot(highlighted),
    reason: 'opens ${hovered.opens}',
  );

  await mouse.removePointer();
  await pumpFrames(tester);
  expect(findInkLayer(tester, title), isNot(highlighted));
}

Future<void> _expectCursorOnlyOverOpeningRows(
  WidgetTester tester,
  Random random,
  _PickedMenuRow picked,
) async {
  final RandomMenuRow hovered = picked.row;
  final Finder cell = find.text(pickOne(random, hovered.cellTexts));
  await tester.ensureVisible(cell);
  await tester.pump();

  final MouseCursor? cursor = await readCursorOver(
    tester,
    tester.getCenter(cell),
  );

  final MouseCursor expected = hovered.opens
      ? SystemMouseCursors.click
      : SystemMouseCursors.basic;
  expect(cursor, expected, reason: 'opens ${hovered.opens}');
}

Future<void> checkRightClickListsThatRowsActions(
  WidgetTester tester, {
  required Random random,
  required double width,
}) {
  return _checkOnPickedMenuRow(
    _expectRightClickListsActions,
    tester,
    random: random,
    width: width,
    leastActionCount: 0,
  );
}

Future<void> checkChoiceActsOnClickedRow(
  WidgetTester tester, {
  required Random random,
  required double width,
}) {
  return _checkOnPickedMenuRow(
    _expectChoiceActsOnRow,
    tester,
    random: random,
    width: width,
    leastActionCount: 1,
  );
}

Future<void> checkPrimaryClickTapsWithoutMenu(
  WidgetTester tester, {
  required Random random,
  required double width,
}) {
  return _checkOnPickedMenuRow(
    _expectPrimaryClickTaps,
    tester,
    random: random,
    width: width,
    leastActionCount: 1,
  );
}

Future<void> checkHoverHighlightOnlyWhileHovered(
  WidgetTester tester, {
  required Random random,
  required double width,
}) {
  return _checkOnPickedMenuRow(
    _expectHighlightWhileHovered,
    tester,
    random: random,
    width: width,
    leastActionCount: 0,
  );
}

Future<void> checkCursorShowsOnlyOpeningRows(
  WidgetTester tester, {
  required Random random,
  required double width,
}) {
  return _checkOnPickedMenuRow(
    _expectCursorOnlyOverOpeningRows,
    tester,
    random: random,
    width: width,
    leastActionCount: 1,
  );
}
