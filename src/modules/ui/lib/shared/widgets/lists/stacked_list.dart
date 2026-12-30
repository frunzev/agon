import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_row_data.dart';
import 'package:agent_orchestration/shared/widgets/lists/stacked_list_row.dart';
import 'package:flutter/widgets.dart';

class StackedList extends StatelessWidget {
  const StackedList({required this.rows, super.key});

  final List<ListRowData> rows;

  @override
  Widget build(BuildContext context) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        for (int index = 0; index < rows.length; index += 1) ...<Widget>[
          if (index > 0)
            ColoredBox(
              color: context.colors.line,
              child: const SizedBox(height: AppBorders.thin),
            ),
          StackedListRow(key: rows[index].key, row: rows[index]),
        ],
      ],
    );
  }
}
