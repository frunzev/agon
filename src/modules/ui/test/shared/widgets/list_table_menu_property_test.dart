import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import '../../support/list_row_menu_checks.dart';
import '../../support/random_inputs.dart';
import '../../support/random_menu_rows.dart';

void main() {
  testWidgets(
    'test_list_table_build_row_property_right_click_on_any_cell_lists_'
    'that_rows_actions',
    (WidgetTester tester) async {
      final Random random = seededRandom(94101);

      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        await checkRightClickListsThatRowsActions(
          tester,
          random: random,
          width: randomWideListWidth(random),
        );
      }
    },
  );

  testWidgets(
    'test_list_table_build_row_property_choice_acts_on_the_clicked_row_only',
    (WidgetTester tester) async {
      final Random random = seededRandom(94102);

      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        await checkChoiceActsOnClickedRow(
          tester,
          random: random,
          width: randomWideListWidth(random),
        );
      }
    },
  );

  testWidgets(
    'test_list_table_build_row_property_primary_click_taps_without_a_menu',
    (WidgetTester tester) async {
      final Random random = seededRandom(94103);

      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        await checkPrimaryClickTapsWithoutMenu(
          tester,
          random: random,
          width: randomWideListWidth(random),
        );
      }
    },
  );

  testWidgets(
    'test_list_table_build_row_property_hover_highlight_only_while_an_'
    'opening_row_is_hovered',
    (WidgetTester tester) async {
      final Random random = seededRandom(94104);

      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        await checkHoverHighlightOnlyWhileHovered(
          tester,
          random: random,
          width: randomWideListWidth(random),
        );
      }
    },
  );

  testWidgets('test_list_table_build_row_property_menus_never_make_a_row_look_'
      'clickable', (WidgetTester tester) async {
    final Random random = seededRandom(94105);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      await checkCursorShowsOnlyOpeningRows(
        tester,
        random: random,
        width: randomWideListWidth(random),
      );
    }
  });
}
