import 'dart:math';

import 'package:flutter/gestures.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/widgets/lists/item_action.dart';

import 'app_harness.dart';
import 'hovered_cursor.dart';
import 'item_menus.dart';
import 'random_inputs.dart';
import 'random_menu_rows.dart';

Future<void> checkRightClickListsThatRowsActions(
  WidgetTester tester, {
  required Random random,
  required double width,
}) async {
  final RowEvents log = <String>[];
  final List<RandomMenuRow> rows = buildRandomMenuRows(
    random,
    log,
    leastActionCount: 0,
  );
  await pumpMenuRows(tester, rows: rows, width: width);
  final RandomMenuRow clicked = pickOne(random, rows);

  await rightClick(tester, find.text(pickOne(random, clicked.cellTexts)));

  expect(readMenuLabels(), readActionLabels(clicked.data));
  expect(log, isEmpty);
  await dismissMenu(tester);
}

Future<void> checkChoiceActsOnClickedRow(
  WidgetTester tester, {
  required Random random,
  required double width,
}) async {
  final RowEvents log = <String>[];
  final List<RandomMenuRow> rows = buildRandomMenuRows(
    random,
    log,
    leastActionCount: 1,
  );
  await pumpMenuRows(tester, rows: rows, width: width);
  final RandomMenuRow clicked = pickOne(random, rows);
  final ItemAction chosen = pickOne(random, clicked.data.menuActions);

  await rightClick(tester, find.text(pickOne(random, clicked.cellTexts)));
  await chooseMenuEntry(tester, chosen.label);

  expect(log, <String>[chosen.label]);
}

Future<void> checkPrimaryClickTapsWithoutMenu(
  WidgetTester tester, {
  required Random random,
  required double width,
}) async {
  final RowEvents log = <String>[];
  final List<RandomMenuRow> rows = buildRandomMenuRows(
    random,
    log,
    leastActionCount: 1,
  );
  await pumpMenuRows(tester, rows: rows, width: width);
  final RandomMenuRow clicked = pickOne(random, rows);

  await tester.tap(find.text(clicked.title), kind: PointerDeviceKind.mouse);
  await pumpFrames(tester);

  expect(findMenuEntries(), findsNothing);
  expect(log, <String>[if (clicked.opens) '${clicked.title} tap']);
}

Future<void> checkHoverHighlightOnlyWhileHovered(
  WidgetTester tester, {
  required Random random,
  required double width,
}) async {
  final RowEvents log = <String>[];
  final List<RandomMenuRow> rows = buildRandomMenuRows(
    random,
    log,
    leastActionCount: 0,
  );
  await pumpMenuRows(tester, rows: rows, width: width);
  final RandomMenuRow hovered = pickOne(random, rows);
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

Future<void> checkCursorShowsOnlyOpeningRows(
  WidgetTester tester, {
  required Random random,
  required double width,
}) async {
  final RowEvents log = <String>[];
  final List<RandomMenuRow> rows = buildRandomMenuRows(
    random,
    log,
    leastActionCount: 1,
  );
  await pumpMenuRows(tester, rows: rows, width: width);
  final RandomMenuRow hovered = pickOne(random, rows);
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
