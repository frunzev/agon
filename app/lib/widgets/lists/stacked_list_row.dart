import 'package:flutter/material.dart';

import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/theme/theme_context.dart';
import 'package:agent_orchestration/widgets/lists/item_actions_menu.dart';
import 'package:agent_orchestration/widgets/lists/list_row_data.dart';
import 'package:agent_orchestration/widgets/lists/row_lead.dart';

class StackedListRow extends StatelessWidget {
  const StackedListRow({required this.row, super.key});

  final ListRowData row;

  @override
  Widget build(BuildContext context) {
    final Widget card = InkWell(
      onTap: row.onTap,
      mouseCursor: WidgetStateMouseCursor.clickable,
      child: Container(
        decoration: buildRowDecoration(row.emphasis, context.colors),
        padding: const EdgeInsets.fromLTRB(
          AppSpacing.space3 + AppBorders.selected,
          AppSpacing.space3,
          AppSpacing.space3,
          AppSpacing.space3,
        ),
        child: _placeBesideLead(<Widget>[
          LayoutBuilder(builder: _buildMainAndEnd),
          if (row.meta.isNotEmpty) const SizedBox(height: AppSpacing.space1),
          if (row.meta.isNotEmpty)
            DefaultTextStyle.merge(
              style: context.textStyles.smallMuted,
              child: Wrap(
                spacing: AppSpacing.space4,
                runSpacing: AppSpacing.space1,
                children: row.meta,
              ),
            ),
        ]),
      ),
    );

    return ItemActionsMenuRegion(actions: row.menuActions, child: card);
  }

  Widget _placeBesideLead(List<Widget> content) {
    final Widget column = Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: content,
    );
    final RowLead? lead = row.lead;
    if (lead == null) {
      return column;
    }
    return Row(
      children: <Widget>[
        lead,
        const SizedBox(width: AppSpacing.space4),
        Expanded(child: column),
      ],
    );
  }

  Widget _buildMainAndEnd(BuildContext context, BoxConstraints constraints) {
    final Widget? end = row.end;
    if (end == null) {
      return row.main;
    }

    final double widestEnd = constraints.maxWidth / 2;
    return Row(
      children: <Widget>[
        Expanded(child: row.main),
        const SizedBox(width: AppSpacing.space4),
        ConstrainedBox(
          constraints: BoxConstraints(maxWidth: widestEnd),
          child: end,
        ),
      ],
    );
  }
}
