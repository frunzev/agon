import 'package:agent_orchestration/shared/theme/app_colors.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:flutter/material.dart';

ButtonStyle buildQuietLinkStyle(BuildContext context) {
  final TextStyle labelStyle = DefaultTextStyle.of(context).style
      .merge(context.textStyles.small);
  final TextStyle hoveredLabelStyle = labelStyle.copyWith(
    decoration: TextDecoration.underline,
  );

  return ButtonStyle(
    padding: const WidgetStatePropertyAll<EdgeInsets>(EdgeInsets.zero),
    minimumSize: const WidgetStatePropertyAll<Size>(
      Size(0, AppSpacing.space5),
    ),
    tapTargetSize: MaterialTapTargetSize.shrinkWrap,
    mouseCursor: WidgetStateMouseCursor.clickable,
    overlayColor: const WidgetStatePropertyAll<Color>(AppColors.transparent),
    foregroundColor: WidgetStateProperty<Color>.fromMap(
      <WidgetStatesConstraint, Color>{
        WidgetState.hovered: context.colors.ink,
        WidgetState.any: context.colors.inkMuted,
      },
    ),
    textStyle: WidgetStateProperty<TextStyle>.fromMap(
      <WidgetStatesConstraint, TextStyle>{
        WidgetState.hovered: hoveredLabelStyle,
        WidgetState.any: labelStyle,
      },
    ),
  );
}
