import 'dart:math';

import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/layout_size.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_column.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_row_data.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_row_main.dart';
import 'package:agent_orchestration/shared/widgets/lists/responsive_list.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import '../../support/random_width_pages.dart';
import '../../support/widget_harness.dart';

const double _panelLine = AppBorders.thin;
const double _rowStartInset =
    _panelLine + AppBorders.selected + AppSpacing.space4;
const double _rowEndInset = _panelLine + AppSpacing.space4;
const double _columnGap = AppSpacing.space4;
const double _rowPadding = 12;
const double _endWidgetWidth = 40;
const double _tallEndHeight = 40;
const int _mostMetaCells = 6;
const Key _endKey = ValueKey<String>('row end');
const String _rowTitle = 'mac-studio';
const String _rowMeta = 'Runner';

final class _GridCase {
  const _GridCase({
    required this.columns,
    required this.fractions,
    required this.endMinimum,
  });

  final List<ListColumn> columns;
  final List<double> fractions;
  final double endMinimum;
}

final List<_GridCase> _gridCases = <_GridCase>[
  _GridCase(
    columns: buildStandardColumns(const <String>['A0', 'A1', 'A2', '']),
    fractions: const <double>[2, 1, 1],
    endMinimum: AppSizes.listEndColumnMinimumWidth,
  ),
  _GridCase(
    columns: buildColumnsWithAction(const <String>[
      'A0',
      'A1',
      'A2',
      'A3',
      '',
    ]),
    fractions: const <double>[2, 1, 1, 1],
    endMinimum: AppSizes.listActionColumnMinimumWidth,
  ),
];

List<double> _expectedColumnStarts(_GridCase gridCase, double width) {
  final int gapCount = gridCase.fractions.length;
  double totalFraction = 0;
  for (final double fraction in gridCase.fractions) {
    totalFraction += fraction;
  }

  final double sharedWidth =
      width -
      _rowStartInset -
      _rowEndInset -
      gapCount * _columnGap -
      gridCase.endMinimum;
  final double fractionWidth = sharedWidth / totalFraction;
  final List<double> starts = <double>[];
  double start = _rowStartInset;

  for (final double fraction in gridCase.fractions) {
    starts.add(start);
    start += fraction * fractionWidth + _columnGap;
  }
  starts.add(start);
  return starts;
}

ListRowData _buildRow(int metaCount) {
  return ListRowData(
    main: const ListRowMain(title: _rowTitle),
    meta: <Widget>[
      const Text(_rowMeta),
      for (int index = 1; index < metaCount; index += 1) const Text('x'),
    ],
    end: const SizedBox(
      key: _endKey,
      width: _endWidgetWidth,
      height: _tallEndHeight,
    ),
  );
}

void main() {
  testWidgets('test_list_table_property_columns_follow_the_design_grid', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(7901);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final double width = randomWidth(
        random,
        least: LayoutSize.mediumMinimumWidth,
        most: widestWidth,
      );
      final _GridCase gridCase = pickOne(random, _gridCases);
      await pumpScrollableAtWidth(
        tester,
        width: width,
        child: ResponsiveList(
          columns: gridCase.columns,
          rows: <ListRowData>[_buildRow(gridCase.fractions.length - 1)],
        ),
      );

      final List<double> starts = _expectedColumnStarts(gridCase, width);
      for (int index = 0; index < gridCase.fractions.length; index += 1) {
        final Rect heading = tester.getRect(find.text('A$index'));
        final String reason = 'width $width, column $index';
        expect(heading.left, closeTo(starts[index], 0.5), reason: reason);
      }
      final Rect end = tester.getRect(find.byKey(_endKey));
      expect(
        end.right,
        closeTo(width - _rowEndInset, 0.5),
        reason: 'width $width',
      );
    }
  });

  testWidgets('test_list_table_property_cells_centre_in_the_row', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(7902);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final double width = randomWidth(
        random,
        least: LayoutSize.mediumMinimumWidth,
        most: widestWidth,
      );
      await pumpScrollableAtWidth(
        tester,
        width: width,
        child: ResponsiveList(
          columns: _gridCases.first.columns,
          rows: <ListRowData>[_buildRow(2)],
        ),
      );

      final Rect title = tester.getRect(find.text(_rowTitle));
      final Rect meta = tester.getRect(find.text(_rowMeta));
      final Rect end = tester.getRect(find.byKey(_endKey));
      final String reason = 'width $width';
      expect(title.center.dy, closeTo(end.center.dy, 0.5), reason: reason);
      expect(meta.center.dy, closeTo(end.center.dy, 0.5), reason: reason);
    }
  });

  testWidgets('test_list_table_property_rows_pad_12_on_every_platform', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(7903);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final TargetPlatform platform = pickOne(random, TargetPlatform.values);
      final double width = randomWidth(
        random,
        least: LayoutSize.mediumMinimumWidth,
        most: widestWidth,
      );
      await pumpScrollableOnPlatform(
        tester,
        width: width,
        platform: platform,
        child: ResponsiveList.plain(
          rows: const <ListRowData>[
            ListRowData(
              main: SizedBox(height: _tallEndHeight),
              end: SizedBox(key: _endKey, height: _tallEndHeight),
            ),
          ],
        ),
      );

      final Rect list = tester.getRect(find.byType(ResponsiveList));
      final Rect end = tester.getRect(find.byKey(_endKey));
      final String reason = '$platform at width $width';
      const double inset = _panelLine + _rowPadding;
      expect(end.top - list.top, inset, reason: reason);
      expect(list.bottom - end.bottom, inset, reason: reason);
    }
  });

  testWidgets('test_list_table_property_a_line_adds_its_own_height', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(7905);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final int rowCount = 1 + random.nextInt(5);
      final double width = await pumpAtRandomWidth(
        tester,
        random,
        least: LayoutSize.mediumMinimumWidth,
        child: ResponsiveList.plain(
          rows: <ListRowData>[
            for (int index = 0; index < rowCount; index += 1)
              const ListRowData(
                main: SizedBox(height: _tallEndHeight),
                end: SizedBox(height: _tallEndHeight),
              ),
          ],
        ),
      );

      const double rowHeight = _tallEndHeight + 2 * _rowPadding;
      final double linesBetweenRows = (rowCount - 1) * AppBorders.thin;
      expect(
        tester.getSize(find.byType(ResponsiveList)).height,
        rowCount * rowHeight + linesBetweenRows + 2 * _panelLine,
        reason: 'width $width, $rowCount rows',
      );
    }
  });

  testWidgets('test_list_table_property_refuses_rows_that_miss_the_columns', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(7904);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _GridCase gridCase = pickOne(random, _gridCases);
      final int fittingCount = gridCase.fractions.length - 1;
      final int metaCount = 1 + random.nextInt(_mostMetaCells);
      await pumpScrollableAtWidth(
        tester,
        width: desktopWidth,
        child: ResponsiveList(
          columns: gridCase.columns,
          rows: <ListRowData>[_buildRow(metaCount)],
        ),
      );

      final Object? problem = tester.takeException();
      if (metaCount == fittingCount) {
        expect(problem, isNull);
      } else {
        expect(problem, isArgumentError);
      }
    }
  });
}
