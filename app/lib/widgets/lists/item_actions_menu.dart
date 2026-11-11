import 'dart:async';

import 'package:flutter/material.dart';

import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/theme/layout_density.dart';
import 'package:agent_orchestration/widgets/lists/item_action.dart';

const double _menuMinimumWidth = AppSpacing.space8 * 3;
const EdgeInsets _entryPadding = EdgeInsets.symmetric(
  horizontal: AppSpacing.space3,
);
const String _noActionsProblem = 'A menu needs at least one action';
const String _missingMenuAreaProblem = 'The window has no room for menus';

class ItemActionsMenuRegion extends StatelessWidget {
  const ItemActionsMenuRegion({
    required this.actions,
    required this.child,
    super.key,
  });

  final List<ItemAction> actions;
  final Widget child;

  @override
  Widget build(BuildContext context) {
    if (actions.isEmpty) {
      return child;
    }

    return GestureDetector(
      onSecondaryTapUp: (TapUpDetails details) =>
          _openMenuAt(context, details.globalPosition),
      onLongPressStart: (LongPressStartDetails details) =>
          _openMenuAt(context, details.globalPosition),
      child: child,
    );
  }

  void _openMenuAt(BuildContext context, Offset globalPosition) {
    unawaited(
      showItemActionsMenu(
        context: context,
        globalPosition: globalPosition,
        actions: actions,
      ),
    );
  }
}

Future<void> showItemActionsMenu({
  required BuildContext context,
  required Offset globalPosition,
  required List<ItemAction> actions,
}) async {
  if (actions.isEmpty) {
    throw ArgumentError.value(actions, 'actions', _noActionsProblem);
  }

  final NavigatorState navigator = Navigator.of(context, rootNavigator: true);
  final RenderBox menuArea = _findMenuArea(navigator);
  final Offset pointer = menuArea.globalToLocal(globalPosition);
  final Rect window = Offset.zero & menuArea.size;
  final double entryHeight = AppSizes.controlHeightFor(
    LayoutDensity.of(context),
  );

  final ItemAction? chosenAction = await showMenu<ItemAction>(
    context: context,
    useRootNavigator: true,
    position: RelativeRect.fromRect(pointer & Size.zero, window),
    constraints: const BoxConstraints(minWidth: _menuMinimumWidth),
    items: <PopupMenuEntry<ItemAction>>[
      for (final ItemAction action in actions)
        PopupMenuItem<ItemAction>(
          value: action,
          height: entryHeight,
          padding: _entryPadding,
          child: Text(action.label),
        ),
    ],
  );
  chosenAction?.onSelected();
}

RenderBox _findMenuArea(NavigatorState navigator) {
  final RenderObject? menuArea = navigator.overlay?.context.findRenderObject();
  if (menuArea is! RenderBox) {
    throw StateError(_missingMenuAreaProblem);
  }
  return menuArea;
}
