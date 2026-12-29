import 'package:flutter/material.dart';

import 'package:agent_orchestration/theme/app_colors.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/theme/layout_density.dart';
import 'package:agent_orchestration/theme/theme_context.dart';
import 'package:agent_orchestration/widgets/forms/select_look.dart';

ButtonStyle buildSelectButtonStyle(
  BuildContext context, {
  required SelectLook look,
  required Color restingFill,
  required Color restingText,
}) {
  final AppColors colors = context.colors;
  final double height = AppSizes.controlHeightFor(LayoutDensity.of(context));
  final TextStyle textStyle = DefaultTextStyle.of(context).style
      .merge(look.textStyleIn(context.textStyles));

  return ButtonStyle(
    minimumSize: WidgetStatePropertyAll<Size>(Size(0, height)),
    padding: WidgetStatePropertyAll<EdgeInsets>(
      EdgeInsets.symmetric(
        horizontal: look.horizontalPadding + AppBorders.thin,
      ),
    ),
    backgroundColor: WidgetStateProperty<Color>.fromMap(
      <WidgetStatesConstraint, Color>{
        WidgetState.hovered: look.activeFillIn(colors),
        WidgetState.any: restingFill,
      },
    ),
    foregroundColor: WidgetStateProperty<Color>.fromMap(
      <WidgetStatesConstraint, Color>{
        WidgetState.hovered: colors.ink,
        WidgetState.any: restingText,
      },
    ),
    overlayColor: const WidgetStatePropertyAll<Color>(AppColors.transparent),
    shape: const WidgetStatePropertyAll<OutlinedBorder>(
      RoundedRectangleBorder(
        borderRadius: BorderRadius.all(Radius.circular(AppRadii.control)),
      ),
    ),
    side: WidgetStateProperty<BorderSide?>.fromMap(
      <WidgetStatesConstraint, BorderSide?>{
        WidgetState.focused: BorderSide(
          color: colors.action,
          width: AppBorders.selected,
        ),
      },
    ),
    textStyle: WidgetStatePropertyAll<TextStyle>(textStyle),
    tapTargetSize: MaterialTapTargetSize.shrinkWrap,
    mouseCursor: WidgetStateMouseCursor.clickable,
  );
}
