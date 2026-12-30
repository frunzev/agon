import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/lists/item_actions_menu.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_row_data.dart';
import 'package:flutter/material.dart';

const double _widestEndShare = 0.7;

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
    final Widget? lead = row.lead;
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

    final double widestEnd = constraints.maxWidth * _widestEndShare;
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
