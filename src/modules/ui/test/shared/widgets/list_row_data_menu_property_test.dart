import 'dart:math';

import 'package:agent_orchestration/shared/widgets/lists/list_row_data.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/item_menus.dart';
import '../../support/list_row_menu_checks.dart';
import '../../support/random_inputs.dart';
import '../../support/random_menu_rows.dart';

void main() {
  test('test_list_row_data_property_menu_actions_default_to_none', () {
    final Random random = seededRandom(94112);

    for (int i = 0; i < propertyIterations; i += 1) {
      final ListRowData row = ListRowData(
        main: Text(randomText(random)),
        onTap: random.nextBool() ? () {} : null,
      );
      expect(row.menuActions, isEmpty);
    }
  });

  test('test_list_row_data_property_keeps_menu_actions_in_their_order', () {
    final Random random = seededRandom(94113);

    for (int i = 0; i < propertyIterations; i += 1) {
      final RowEvents log = <String>[];
      final RandomMenuRow row = buildRandomMenuRow(
        random,
        i,
        log,
        leastActionCount: 0,
      );
      expect(readActionLabels(row.data), <String>[
        for (int action = 0; action < row.data.menuActions.length; action += 1)
          'Row $i action $action',
      ]);
      expect(log, isEmpty);
    }
  });

  test('test_list_row_data_property_menu_actions_stay_apart_from_the_tap', () {
    final Random random = seededRandom(94114);

    for (int i = 0; i < propertyIterations; i += 1) {
      final RowEvents log = <String>[];
      final RandomMenuRow row = buildRandomMenuRow(
        random,
        i,
        log,
        leastActionCount: 1,
      );
      final VoidCallback? onTap = row.data.onTap;

      onTap?.call();

      expect(log, <String>[if (row.opens) 'Row $i tap']);
      expect(onTap != null, row.opens);
    }
  });

  testWidgets('test_responsive_list_property_menus_work_at_any_width', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(94115);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      await checkChoiceActsOnClickedRow(
        tester,
        random: random,
        width: randomAnyListWidth(random),
      );
    }
  });
}
