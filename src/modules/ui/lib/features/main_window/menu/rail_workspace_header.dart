import 'package:agent_orchestration/shared/icons/app_icon.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/app_typography.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:flutter/material.dart';

class RailWorkspaceHeader extends StatelessWidget {
  const RailWorkspaceHeader({
    required this.workspaceName,
    required this.deviceName,
    required this.onPressed,
    super.key,
  });

  final String workspaceName;
  final String deviceName;
  final VoidCallback onPressed;

  @override
  Widget build(BuildContext context) {
    return InkWell(
      onTap: onPressed,
      mouseCursor: WidgetStateMouseCursor.clickable,
      borderRadius: BorderRadius.circular(AppRadii.control),
      child: Padding(
        padding: const EdgeInsets.symmetric(
          horizontal: AppSpacing.space3,
          vertical: AppSpacing.space2,
        ),
        child: Row(
          children: <Widget>[
            Expanded(
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: <Widget>[
                  Text(
                    workspaceName,
                    style: context.textStyles.displayHeading.copyWith(
                      height: AppLineHeights.body,
                    ),
                  ),
                  Text(
                    deviceName,
                    style: context.textStyles.caption.copyWith(
                      color: context.colors.inkMuted,
                    ),
                  ),
                ],
              ),
            ),
            const SizedBox(width: AppSpacing.space2),
            AppIcon(AppIconKind.chevronDown, color: context.colors.inkMuted),
          ],
        ),
      ),
    );
  }
}
