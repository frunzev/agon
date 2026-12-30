import 'dart:math';

import 'package:agent_orchestration/shared/icons/app_icon.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/theme/app_palettes.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_column.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_panel.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_row_data.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_row_main.dart';
import 'package:agent_orchestration/shared/widgets/lists/responsive_list.dart';
import 'package:agent_orchestration/shared/widgets/lists/row_lead.dart';
import 'package:agent_orchestration/shared/widgets/lists/stacked_list.dart';
import 'package:agent_orchestration/shared/widgets/lists/stacked_list_row.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/widget_harness.dart';

List<ListRowData> _buildLedRows(Random random, int count) {
  return <ListRowData>[
    for (int index = 0; index < count; index += 1)
      ListRowData(
        lead: RowLead(
          icon: pickOne(random, <AppIconKind>[
            AppIconKind.computer,
            AppIconKind.phone,
          ]),
          tone: pickOne(random, RowLeadTone.values),
        ),
        main: ListRowMain(title: 'row $index'),
        meta: const <Widget>[Text('role'), Text('slots')],
        end: const Text('end'),
      ),
  ];
}

void main() {
  test('test_color_in_property_every_lead_tone_has_its_own_color', () {
    final Set<Color> shownColors = <Color>{
      for (final RowLeadTone tone in RowLeadTone.values)
        tone.colorIn(lightAppColors),
    };
    expect(shownColors.length, RowLeadTone.values.length);
  });

  testWidgets('test_responsive_list_property_leads_stand_before_the_title', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1500701);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final int count = 1 + random.nextInt(4);
      final double width = randomWidth(
        random,
        least: narrowestWidth,
        most: widestWidth,
      );
      await pumpScrollableAtWidth(
        tester,
        width: width,
        child: ResponsiveList(
          columns: buildStandardColumns(const <String>['A', 'B', 'C', 'D']),
          rows: _buildLedRows(random, count),
        ),
      );

      expect(find.byType(ListPanel), findsOneWidget);
      for (int index = 0; index < count; index += 1) {
        final Rect icon = tester.getRect(find.byType(AppIcon).at(index));
        final Rect title = tester.getRect(find.text('row $index'));
        expect(icon.right, lessThan(title.left), reason: '$width');
      }
    }
  });

  testWidgets('test_list_panel_property_rows_start_inside_the_line', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1500703);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      await pumpScrollableAtWidth(
        tester,
        width: randomWidth(random, least: narrowestWidth, most: widestWidth),
        child: const ListPanel(child: SizedBox(height: 40)),
      );

      final Rect panel = tester.getRect(find.byType(ListPanel));
      final Rect content = tester.getRect(
        find.descendant(
          of: find.byType(ListPanel),
          matching: find.byWidgetPredicate(
            (Widget widget) => widget is SizedBox && widget.height == 40,
          ),
        ),
      );
      expect(content, panel.deflate(AppBorders.thin));
    }
  });

  testWidgets('test_stacked_list_property_one_line_between_rows', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1500702);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final int count = 1 + random.nextInt(5);
      await pumpScrollableAtWidth(
        tester,
        width: narrowestWidth,
        child: StackedList(rows: _buildLedRows(random, count)),
      );

      final Finder rows = find.byType(StackedListRow);
      expect(rows, findsNWidgets(count));
      for (int index = 1; index < count; index += 1) {
        final double previousBottom = tester
            .getRect(rows.at(index - 1))
            .bottom;
        final double top = tester.getRect(rows.at(index)).top;
        expect(top - previousBottom, AppBorders.thin);
      }
    }
  });
}
