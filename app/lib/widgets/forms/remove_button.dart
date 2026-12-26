import 'package:flutter/material.dart';

import 'package:agent_orchestration/icons/app_icon.dart';
import 'package:agent_orchestration/icons/app_icon_kind.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/theme/theme_context.dart';

class RemoveButton extends StatelessWidget {
  const RemoveButton({
    required this.removedName,
    required this.onPressed,
    super.key,
  });

  final String removedName;
  final VoidCallback onPressed;

  @override
  Widget build(BuildContext context) {
    final String removeHint = 'Remove $removedName';

    return Tooltip(
      message: removeHint,
      excludeFromSemantics: true,
      child: Semantics(
        container: true,
        button: true,
        label: removeHint,
        onTap: onPressed,
        excludeSemantics: true,
        child: InkWell(
          onTap: onPressed,
          mouseCursor: WidgetStateMouseCursor.clickable,
          hoverColor: context.colors.line,
          borderRadius: BorderRadius.circular(AppRadii.control),
          child: SizedBox.square(
            dimension: AppSpacing.space5,
            child: Center(
              child: AppIcon(
                AppIconKind.close,
                size: AppIconSize.small,
                color: context.colors.inkMuted,
              ),
            ),
          ),
        ),
      ),
    );
  }
}
