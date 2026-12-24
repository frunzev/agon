import 'package:flutter/material.dart';

import 'package:agent_orchestration/icons/app_icon.dart';
import 'package:agent_orchestration/icons/app_icon_kind.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/theme/app_typography.dart';
import 'package:agent_orchestration/theme/theme_context.dart';

class RemovableTag extends StatelessWidget {
  const RemovableTag({
    required this.label,
    required this.onRemoved,
    super.key,
  });

  final String label;
  final ValueChanged<String> onRemoved;

  @override
  Widget build(BuildContext context) {
    final String removeHint = 'Remove $label';

    return Container(
      padding: const EdgeInsets.only(left: AppSpacing.space2),
      decoration: BoxDecoration(
        color: context.colors.actionTint,
        borderRadius: BorderRadius.circular(AppRadii.control),
      ),
      child: Row(
        mainAxisSize: MainAxisSize.min,
        children: <Widget>[
          Flexible(
            child: Text(
              label,
              style: context.textStyles.small.merge(AppTextStyles.monospace),
            ),
          ),
          const SizedBox(width: AppSpacing.space1),
          Tooltip(
            message: removeHint,
            excludeFromSemantics: true,
            child: Semantics(
              container: true,
              button: true,
              label: removeHint,
              onTap: _remove,
              excludeSemantics: true,
              child: InkWell(
                onTap: _remove,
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
          ),
        ],
      ),
    );
  }

  void _remove() => onRemoved(label);
}
