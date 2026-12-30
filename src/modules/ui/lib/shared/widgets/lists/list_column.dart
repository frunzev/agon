import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:flutter/widgets.dart';

const int _standardColumnCount = 4;
const int _actionColumnCount = 5;
const double _firstColumnFlex = 2;
const double _otherColumnFlex = 1;

final class ListColumn {
  ListColumn.flexible({required this.label, required double flex})
    : tableWidth = FlexColumnWidth(flex),
      cellAlignment = Alignment.centerLeft;

  ListColumn.content({required this.label, required double minimumWidth})
    : tableWidth = MaxColumnWidth(
        FixedColumnWidth(minimumWidth),
        const IntrinsicColumnWidth(),
      ),
      cellAlignment = Alignment.centerRight;

  const ListColumn.trailing({required this.label})
    : tableWidth = const IntrinsicColumnWidth(),
      cellAlignment = Alignment.centerRight;

  final String label;
  final TableColumnWidth tableWidth;
  final Alignment cellAlignment;
}

List<ListColumn> buildStandardColumns(List<String> labels) {
  return _buildColumnsEndingInContent(
    labels: labels,
    columnCount: _standardColumnCount,
    countProblem: 'Lists have four columns',
    endColumnMinimumWidth: AppSizes.listEndColumnMinimumWidth,
  );
}

List<ListColumn> buildColumnsWithAction(List<String> labels) {
  return _buildColumnsEndingInContent(
    labels: labels,
    columnCount: _actionColumnCount,
    countProblem: 'Action lists have five',
    endColumnMinimumWidth: AppSizes.listActionColumnMinimumWidth,
  );
}

List<ListColumn> _buildColumnsEndingInContent({
  required List<String> labels,
  required int columnCount,
  required String countProblem,
  required double endColumnMinimumWidth,
}) {
  if (labels.length != columnCount) {
    throw ArgumentError.value(labels, 'labels', countProblem);
  }

  final int endColumnIndex = columnCount - 1;
  final List<ListColumn> columns = <ListColumn>[];
  for (int i = 0; i < endColumnIndex; i += 1) {
    final double flex = i == 0 ? _firstColumnFlex : _otherColumnFlex;
    columns.add(ListColumn.flexible(label: labels[i], flex: flex));
  }

  columns.add(
    ListColumn.content(
      label: labels[endColumnIndex],
      minimumWidth: endColumnMinimumWidth,
    ),
  );
  return columns;
}

final List<ListColumn> plainColumns = List<ListColumn>.unmodifiable(
  <ListColumn>[
    ListColumn.flexible(label: '', flex: 1),
    const ListColumn.trailing(label: ''),
  ],
);
