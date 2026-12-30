import 'dart:math';

import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_column.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';

typedef _ColumnBuilder = List<ListColumn> Function(List<String> labels);

typedef _ColumnShape = ({
  _ColumnBuilder buildColumns,
  int columnCount,
  double endColumnMinimumWidth,
});

final List<_ColumnShape> _columnShapes = <_ColumnShape>[
  (
    buildColumns: buildStandardColumns,
    columnCount: 4,
    endColumnMinimumWidth: AppSizes.listEndColumnMinimumWidth,
  ),
  (
    buildColumns: buildColumnsWithAction,
    columnCount: 5,
    endColumnMinimumWidth: AppSizes.listActionColumnMinimumWidth,
  ),
];

double _readFlex(ListColumn column) {
  final TableColumnWidth width = column.tableWidth;
  if (width is! FlexColumnWidth) {
    throw StateError('column ${column.label} is not flexible');
  }
  return width.value;
}

void main() {
  test('test_build_columns_ending_in_content_property_keeps_labels_widest_'
      'first_and_content_sized_end', () {
    final Random random = seededRandom(1193501);

    for (int i = 0; i < propertyIterations; i += 1) {
      final _ColumnShape shape = pickOne(random, _columnShapes);
      final List<String> labels = <String>[
        for (int index = 0; index < shape.columnCount; index += 1)
          randomText(random),
      ];

      final List<ListColumn> columns = shape.buildColumns(labels);

      final List<String> keptLabels = <String>[
        for (final ListColumn column in columns) column.label,
      ];
      expect(keptLabels, labels);

      final double firstFlex = _readFlex(columns.first);
      for (int index = 1; index < columns.length - 1; index += 1) {
        expect(_readFlex(columns[index]), lessThan(firstFlex));
      }

      final ListColumn endColumn = columns.last;
      expect(endColumn.tableWidth, isA<MaxColumnWidth>());
      final MaxColumnWidth endWidth = endColumn.tableWidth as MaxColumnWidth;
      expect(endWidth.a, isA<FixedColumnWidth>());
      expect(
        (endWidth.a as FixedColumnWidth).value,
        shape.endColumnMinimumWidth,
      );
      expect(endColumn.cellAlignment, Alignment.centerRight);
      for (final ListColumn column in columns.take(columns.length - 1)) {
        expect(column.cellAlignment, Alignment.centerLeft);
      }
    }
  });
}
