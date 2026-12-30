import 'package:agent_orchestration/shared/theme/app_colors.dart';
import 'package:agent_orchestration/shared/theme/app_palettes.dart';
import 'package:flutter/material.dart';

AppColors appColorsFor(Brightness brightness) {
  return switch (brightness) {
    Brightness.light => lightAppColors,
    Brightness.dark => darkAppColors,
  };
}

Brightness oppositeOf(Brightness brightness) {
  return switch (brightness) {
    Brightness.light => Brightness.dark,
    Brightness.dark => Brightness.light,
  };
}

Set<Color> listAppColors(AppColors colors) {
  return <Color>{
    colors.ground,
    colors.paper,
    colors.raised,
    colors.sunken,
    colors.ink,
    colors.inkMuted,
    colors.line,
    colors.lineStrong,
    colors.fieldLine,
    colors.fieldFill,
    colors.filterFill,
    colors.softFill,
    colors.softFillHovered,
    colors.action,
    colors.actionTint,
    colors.actionFill,
    colors.attention,
    colors.attentionTint,
    colors.danger,
    colors.dangerTint,
    colors.dangerFill,
    colors.onFill,
    colors.addedTint,
    colors.codeKeyword,
    colors.codeString,
    colors.codeFunction,
    colors.codeNumber,
    colors.shadow,
  };
}

Set<Color> listColorsOnlyIn(Brightness brightness) {
  final Set<Color> ownColors = listAppColors(appColorsFor(brightness));
  final Set<Color> otherColors = listAppColors(
    appColorsFor(oppositeOf(brightness)),
  );
  return ownColors.difference(otherColors);
}
