import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/theme/app_colors.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/widgets/lists/item_action.dart';
import 'package:agent_orchestration/widgets/lists/row_lead.dart';

enum RowEmphasis { normal, current }

final class ListRowData {
  const ListRowData({
    required this.main,
    this.key,
    this.lead,
    this.meta = const <Widget>[],
    this.end,
    this.onTap,
    this.menuActions = const <ItemAction>[],
    this.emphasis = RowEmphasis.normal,
  });

  final LocalKey? key;
  final RowLead? lead;
  final Widget main;
  final List<Widget> meta;
  final Widget? end;
  final VoidCallback? onTap;
  final List<ItemAction> menuActions;
  final RowEmphasis emphasis;
}

BoxDecoration buildRowDecoration(RowEmphasis emphasis, AppColors colors) {
  final bool isCurrent = emphasis == RowEmphasis.current;

  return BoxDecoration(
    color: isCurrent ? colors.actionTint : null,
    border: Border(
      left: BorderSide(
        color: isCurrent ? colors.action : AppColors.transparent,
        width: AppBorders.selected,
      ),
    ),
  );
}
