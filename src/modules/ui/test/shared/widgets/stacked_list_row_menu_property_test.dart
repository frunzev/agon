import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import '../../support/app_harness.dart';
import '../../support/item_menus.dart';
import '../../support/list_row_menu_checks.dart';
import '../../support/random_inputs.dart';
import '../../support/random_menu_rows.dart';

void main() {
  testWidgets(
    'test_stacked_list_row_build_property_right_click_lists_that_rows_'
    'actions',
    (WidgetTester tester) async {
      final Random random = seededRandom(94106);

      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        await checkRightClickListsThatRowsActions(
          tester,
          random: random,
          width: randomCompactListWidth(random),
        );
      }
    },
  );

  testWidgets(
    'test_stacked_list_row_build_property_long_press_lists_that_rows_'
    'actions',
    (WidgetTester tester) async {
      final Random random = seededRandom(94107);

      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final RowEvents log = <String>[];
        final List<RandomMenuRow> rows = buildRandomMenuRows(
          random,
          log,
          leastActionCount: 0,
        );
        await pumpMenuRows(
          tester,
          rows: rows,
          width: randomCompactListWidth(random),
        );
        final RandomMenuRow pressed = pickOne(random, rows);
        final Finder cell = find.text(pickOne(random, pressed.cellTexts));
        await tester.ensureVisible(cell);
        await tester.pump();

        await tester.longPress(cell);
        await pumpFrames(tester);

        expect(readMenuLabels(), readActionLabels(pressed.data));
        expect(log, isEmpty);
      }
    },
  );

  testWidgets(
    'test_stacked_list_row_build_property_choice_acts_on_the_clicked_row_'
    'only',
    (WidgetTester tester) async {
      final Random random = seededRandom(94108);

      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        await checkChoiceActsOnClickedRow(
          tester,
          random: random,
          width: randomCompactListWidth(random),
        );
      }
    },
  );

  testWidgets(
    'test_stacked_list_row_build_property_primary_click_taps_without_a_menu',
    (WidgetTester tester) async {
      final Random random = seededRandom(94109);

      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        await checkPrimaryClickTapsWithoutMenu(
          tester,
          random: random,
          width: randomCompactListWidth(random),
        );
      }
    },
  );

  testWidgets(
    'test_stacked_list_row_build_property_hover_highlight_only_while_an_'
    'opening_row_is_hovered',
    (WidgetTester tester) async {
      final Random random = seededRandom(94110);

      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        await checkHoverHighlightOnlyWhileHovered(
          tester,
          random: random,
          width: randomCompactListWidth(random),
        );
      }
    },
  );

  testWidgets(
    'test_stacked_list_row_build_property_menus_never_make_a_row_look_'
    'clickable',
    (WidgetTester tester) async {
      final Random random = seededRandom(94111);

      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        await checkCursorShowsOnlyOpeningRows(
          tester,
          random: random,
          width: randomCompactListWidth(random),
        );
      }
    },
  );
}
