import 'package:agent_orchestration/shared/theme/app_colors.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/field_padding.dart';
import 'package:agent_orchestration/shared/theme/layout_density.dart';
import 'package:agent_orchestration/shared/theme/ringed_field_border.dart';
import 'package:flutter/material.dart';

InputDecorationThemeData buildFieldTheme(AppColors colors) {
  return InputDecorationThemeData(
    filled: true,
    fillColor: WidgetStateColor.resolveWith(
      (Set<WidgetState> states) => _chooseFill(colors, states),
    ),
    hoverColor: AppColors.transparent,
    isDense: true,
    contentPadding: singleLineFieldPaddingFor(LayoutDensity.touch),
    hintStyle: TextStyle(color: colors.inkMuted),
    border: WidgetStateInputBorder.resolveWith(
      (Set<WidgetState> states) => chooseFieldBorder(colors, states),
    ),
  );
}

InputBorder chooseFieldBorder(AppColors colors, Set<WidgetState> states) {
  if (states.contains(WidgetState.disabled)) {
    return _buildPlainBorder(colors.line);
  }
  if (states.contains(WidgetState.error)) {
    return _buildRingedBorder(
      lineColor: colors.danger,
      ringColor: colors.dangerTint,
    );
  }
  if (states.contains(WidgetState.focused)) {
    return _buildRingedBorder(
      lineColor: colors.action,
      ringColor: colors.actionTint,
    );
  }
  if (states.contains(WidgetState.hovered)) {
    return _buildPlainBorder(colors.inkMuted);
  }
  return _buildPlainBorder(colors.fieldLine);
}

Color _chooseFill(AppColors colors, Set<WidgetState> states) {
  if (states.contains(WidgetState.disabled)) {
    return colors.sunken;
  }
  return colors.fieldFill;
}

const BorderRadius _fieldRadius = BorderRadius.all(
  Radius.circular(AppRadii.control),
);

InputBorder _buildPlainBorder(Color lineColor) {
  return OutlineInputBorder(
    gapPadding: 0,
    borderRadius: _fieldRadius,
    borderSide: BorderSide(color: lineColor),
  );
}

InputBorder _buildRingedBorder({
  required Color lineColor,
  required Color ringColor,
}) {
  return RingedFieldBorder(
    ringColor: ringColor,
    borderRadius: _fieldRadius,
    borderSide: BorderSide(color: lineColor),
  );
}
