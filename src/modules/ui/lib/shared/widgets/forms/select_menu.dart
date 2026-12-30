import 'package:agent_orchestration/shared/theme/app_colors.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/layout_size.dart';
import 'package:agent_orchestration/shared/widgets/forms/select_entry.dart';
import 'package:agent_orchestration/shared/widgets/forms/select_menu_list.dart';
import 'package:agent_orchestration/shared/widgets/forms/select_menu_placement.dart';
import 'package:flutter/material.dart';

const String _dismissLabel = 'Close';

Future<SelectOption<T>?> showSelectMenu<T>({
  required BuildContext context,
  required List<SelectEntry<T>> entries,
  required T value,
}) {
  final NavigatorState navigator = Navigator.of(context, rootNavigator: true);
  final RenderBox anchorBox = context.findRenderObject()! as RenderBox;
  final RenderObject window = navigator.overlay!.context.findRenderObject()!;
  final Rect anchor =
      anchorBox.localToGlobal(Offset.zero, ancestor: window) & anchorBox.size;

  return showGeneralDialog<SelectOption<T>>(
    context: context,
    barrierDismissible: true,
    barrierLabel: _dismissLabel,
    barrierColor: AppColors.transparent,
    transitionDuration: AppDurations.micro,
    pageBuilder: (BuildContext menuContext, Animation<double> _, _) =>
        CustomSingleChildLayout(
          delegate: LayoutSize.of(menuContext).isCompact
              ? const BottomEdgeMenuPlacement()
              : AnchoredMenuPlacement(anchor: anchor),
          child: SelectMenuList<T>(
            entries: entries,
            value: value,
            onChosen: Navigator.of(menuContext).pop,
          ),
        ),
  );
}
