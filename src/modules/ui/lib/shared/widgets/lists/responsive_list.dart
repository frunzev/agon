import 'package:agent_orchestration/shared/theme/layout_size.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_column.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_panel.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_row_data.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_table.dart';
import 'package:agent_orchestration/shared/widgets/lists/stacked_list.dart';
import 'package:flutter/widgets.dart';

class ResponsiveList extends StatelessWidget {
  const ResponsiveList({required this.columns, required this.rows, super.key})
    : heading = ListHeading.shown;

  ResponsiveList.plain({required this.rows, super.key})
    : columns = plainColumns,
      heading = ListHeading.hidden;

  final List<ListColumn> columns;
  final List<ListRowData> rows;
  final ListHeading heading;

  @override
  Widget build(BuildContext context) {
    return ListPanel(
      child: LayoutSize.of(context).isCompact
          ? StackedList(rows: rows)
          : ListTable(columns: columns, rows: rows, heading: heading),
    );
  }
}
