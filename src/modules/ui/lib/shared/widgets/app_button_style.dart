import 'package:agent_orchestration/shared/theme/app_colors.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/app_typography.dart';
import 'package:agent_orchestration/shared/theme/layout_density.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:flutter/material.dart';

const double _hoverBlend = 0.1;
const Color _darkeningColor = Color(0xFF000000);
const EdgeInsets _touchButtonPadding = EdgeInsets.symmetric(
  horizontal: AppSpacing.space4 + AppBorders.thin,
  vertical: AppSpacing.space2 + AppBorders.thin,
);
const EdgeInsets _denseButtonPadding = EdgeInsets.symmetric(
  horizontal: AppSpacing.space3 + AppBorders.thin,
  vertical: AppSpacing.space1 + AppBorders.thin,
);

EdgeInsets buttonPaddingFor(LayoutDensity layoutDensity) {
  if (layoutDensity.isTouch) {
    return _touchButtonPadding;
  }
  return _denseButtonPadding;
}

enum ButtonTone {
  secondary,
  primary,
  danger,
  quiet,
  pressed;

  Color fillIn(AppColors colors) {
    return switch (this) {
      ButtonTone.secondary => colors.softFill,
      ButtonTone.primary => colors.actionFill,
      ButtonTone.danger => colors.dangerFill,
      ButtonTone.quiet => AppColors.transparent,
      ButtonTone.pressed => colors.actionTint,
    };
  }

  Color disabledFillIn(AppColors colors) {
    return switch (this) {
      ButtonTone.quiet => AppColors.transparent,
      _ => colors.softFill,
    };
  }

  Color hoverFillIn(AppColors colors) {
    return switch (this) {
      ButtonTone.secondary || ButtonTone.quiet => colors.softFillHovered,
      ButtonTone.pressed => Color.lerp(
        colors.actionTint,
        colors.raised,
        _hoverBlend,
      )!,
      ButtonTone.primary || ButtonTone.danger => Color.lerp(
        fillIn(colors),
        _darkeningColor,
        _hoverBlend,
      )!,
    };
  }

  Color textIn(AppColors colors) {
    return switch (this) {
      ButtonTone.secondary => colors.ink,
      ButtonTone.primary || ButtonTone.danger => colors.onFill,
      ButtonTone.quiet => colors.inkMuted,
      ButtonTone.pressed => colors.action,
    };
  }

  Color hoverTextIn(AppColors colors) {
    return switch (this) {
      ButtonTone.quiet => colors.ink,
      _ => textIn(colors),
    };
  }
}

ButtonStyle buildAppButtonStyle(
  BuildContext context, {
  required ButtonTone tone,
  required EdgeInsets padding,
  required Size minimumSize,
  double cornerRadius = AppRadii.control,
}) {
  final AppColors colors = context.colors;
  final TextStyle labelStyle = DefaultTextStyle.of(context).style
      .copyWith(fontWeight: AppFontWeights.medium);

  return ButtonStyle(
    minimumSize: WidgetStatePropertyAll<Size>(minimumSize),
    padding: WidgetStatePropertyAll<EdgeInsets>(padding),
    backgroundColor: WidgetStateProperty<Color>.fromMap(
      <WidgetStatesConstraint, Color>{
        WidgetState.disabled: tone.disabledFillIn(colors),
        WidgetState.hovered: tone.hoverFillIn(colors),
        WidgetState.any: tone.fillIn(colors),
      },
    ),
    foregroundColor: WidgetStateProperty<Color>.fromMap(
      <WidgetStatesConstraint, Color>{
        WidgetState.disabled: colors.inkMuted,
        WidgetState.hovered: tone.hoverTextIn(colors),
        WidgetState.any: tone.textIn(colors),
      },
    ),
    overlayColor: const WidgetStatePropertyAll<Color>(AppColors.transparent),
    side: WidgetStateProperty<BorderSide?>.fromMap(
      <WidgetStatesConstraint, BorderSide?>{
        WidgetState.focused: BorderSide(
          color: colors.action,
          width: AppBorders.selected,
        ),
        if (tone == ButtonTone.pressed)
          WidgetState.any: BorderSide(color: colors.action),
      },
    ),
    shape: WidgetStatePropertyAll<OutlinedBorder>(
      RoundedRectangleBorder(
        borderRadius: BorderRadius.circular(cornerRadius),
      ),
    ),
    textStyle: WidgetStatePropertyAll<TextStyle>(labelStyle),
    tapTargetSize: MaterialTapTargetSize.shrinkWrap,
    mouseCursor: WidgetStateMouseCursor.clickable,
  );
}
