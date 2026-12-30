import 'package:agent_orchestration/shared/theme/app_typography.dart';
import 'package:agent_orchestration/shared/theme/layout_density.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:flutter/widgets.dart';

TextStyle buildInputTextStyle(BuildContext context) {
  final LayoutDensity layoutDensity = LayoutDensity.of(context);
  return context.textStyles.body.copyWith(
    fontSize: layoutDensity.isTouch
        ? AppFontSizes.body
        : AppFontSizes.inputBeforeDensity,
  );
}
