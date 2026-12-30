import 'package:agent_orchestration/shared/widgets/lists/list_group.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_panel.dart';
import 'package:agent_orchestration/shared/widgets/lists/row_divider.dart';
import 'package:flutter/material.dart';

class TaskGroupSection extends StatelessWidget {
  const TaskGroupSection({required this.label, required this.rows, super.key});

  final String label;
  final List<Widget> rows;

  @override
  Widget build(BuildContext context) {
    return ListGroup(
      label: label,
      count: rows.length,
      list: ListPanel(
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: _separateRows(),
        ),
      ),
    );
  }

  List<Widget> _separateRows() {
    final List<Widget> separated = <Widget>[];
    for (final Widget row in rows) {
      if (separated.isNotEmpty) {
        separated.add(const RowDivider());
      }
      separated.add(row);
    }
    return separated;
  }
}
