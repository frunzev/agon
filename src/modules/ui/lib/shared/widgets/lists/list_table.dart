import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/lists/item_actions_menu.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_column.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_row_data.dart';
import 'package:agent_orchestration/shared/widgets/lists/row_lead.dart';
import 'package:agent_orchestration/shared/widgets/lists/word_safe_box.dart';
import 'package:flutter/material.dart';

const double _rowEndInset = AppSpacing.space4;
const double _rowStartInset = _rowEndInset + AppBorders.selected;
const double _columnGap = AppSpacing.space4;
const double _mostWordOverhang = _columnGap - AppSpacing.space1;
const EdgeInsets _headingPadding = EdgeInsets.symmetric(
  vertical: AppSpacing.space2,
);
const EdgeInsets _rowPadding = EdgeInsets.symmetric(
  vertical: AppSpacing.space3,
);

enum ListHeading { shown, hidden }

class ListTable extends StatelessWidget {
  const ListTable({
    required this.columns,
    required this.rows,
    required this.heading,
    super.key,
  });

  final List<ListColumn> columns;
  final List<ListRowData> rows;
  final ListHeading heading;

  @override
  Widget build(BuildContext context) {
    return Table(
      columnWidths: _buildColumnWidths(),
      defaultVerticalAlignment: TableCellVerticalAlignment.intrinsicHeight,
      children: _separateRows(context, <TableRow>[
        if (heading == ListHeading.shown) _buildHeadingRow(context),
        for (final ListRowData row in rows) _buildRow(context, row),
      ]),
    );
  }

  List<TableRow> _separateRows(BuildContext context, List<TableRow> shown) {
    final List<TableRow> separated = <TableRow>[];
    for (final TableRow row in shown) {
      if (separated.isNotEmpty) {
        separated.add(_buildLine(context, row.children.length));
      }
      separated.add(row);
    }
    return separated;
  }

  TableRow _buildLine(BuildContext context, int cellCount) {
    return TableRow(
      decoration: BoxDecoration(color: context.colors.line),
      children: List<Widget>.filled(
        cellCount,
        const SizedBox(height: AppBorders.thin),
      ),
    );
  }

  bool get _hasLeads => rows.any(_hasLead);

  bool _hasLead(ListRowData row) => row.lead != null;

  Map<int, TableColumnWidth> _buildColumnWidths() {
    final List<TableColumnWidth> widths = <TableColumnWidth>[
      const FixedColumnWidth(_rowStartInset),
      if (_hasLeads) ...const <TableColumnWidth>[
        FixedColumnWidth(RowLead.width),
        FixedColumnWidth(_columnGap),
      ],
    ];

    for (int index = 0; index < columns.length; index += 1) {
      if (index > 0) {
        widths.add(const FixedColumnWidth(_columnGap));
      }
      widths.add(columns[index].tableWidth);
    }

    widths.add(const FixedColumnWidth(_rowEndInset));
    return widths.asMap();
  }

  TableRow _buildHeadingRow(BuildContext context) {
    final List<Widget> cells = <Widget>[
      if (_hasLeads) const SizedBox.shrink(),
      for (final ListColumn column in columns)
        Padding(
          padding: _headingPadding,
          child: ExcludeSemantics(
            child: Align(
              alignment: column.cellAlignment,
              heightFactor: 1,
              child: Text(column.label, style: context.textStyles.smallMuted),
            ),
          ),
        ),
    ];

    return TableRow(
      decoration: BoxDecoration(color: context.colors.sunken),
      children: _surroundWithSpacers(cells, const SizedBox.shrink()),
    );
  }

  TableRow _buildRow(BuildContext context, ListRowData row) {
    final List<Widget> cells = <Widget>[
      row.main,
      for (final Widget meta in row.meta)
        WordSafeBox(
          mostExtraWidth: _mostWordOverhang,
          child: DefaultTextStyle.merge(
            style: context.textStyles.smallMuted,
            child: meta,
          ),
        ),
      WordSafeBox(
        mostExtraWidth: _mostWordOverhang,
        child: row.end ?? const SizedBox.shrink(),
      ),
    ];
    if (cells.length != columns.length) {
      throw ArgumentError('A row needs ${columns.length} cells');
    }

    final List<Widget> placedCells = <Widget>[
      if (_hasLeads) _buildCell(row, row.lead ?? const SizedBox.shrink()),
      for (int index = 0; index < cells.length; index += 1)
        _buildCell(
          row,
          Align(
            alignment: columns[index].cellAlignment,
            child: Padding(padding: _rowPadding, child: cells[index]),
          ),
        ),
    ];
    final Widget spacer = _buildCell(row, const SizedBox.shrink());

    return TableRow(
      key: row.key,
      decoration: buildRowDecoration(row.emphasis, context.colors),
      children: _surroundWithSpacers(placedCells, spacer),
    );
  }

  Widget _buildCell(ListRowData row, Widget content) {
    return ItemActionsMenuRegion(
      actions: row.menuActions,
      child: TableRowInkWell(
        onTap: row.onTap,
        mouseCursor: WidgetStateMouseCursor.clickable,
        child: content,
      ),
    );
  }

  List<Widget> _surroundWithSpacers(List<Widget> cells, Widget spacer) {
    final List<Widget> spaced = <Widget>[spacer];

    for (final Widget cell in cells) {
      spaced.add(cell);
      spaced.add(spacer);
    }

    return spaced;
  }
}
