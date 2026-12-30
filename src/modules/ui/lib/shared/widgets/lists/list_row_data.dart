import 'package:agent_orchestration/shared/theme/app_colors.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/widgets/lists/item_action.dart';
import 'package:flutter/widgets.dart';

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
  final Widget? lead;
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
