import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/theme/app_typography.dart';
import 'package:agent_orchestration/theme/layout_density.dart';
import 'package:agent_orchestration/theme/theme_context.dart';

TextStyle buildInputTextStyle(BuildContext context) {
  final LayoutDensity layoutDensity = LayoutDensity.of(context);
  return context.textStyles.body.copyWith(
    fontSize: layoutDensity.isTouch
        ? AppFontSizes.body
        : AppFontSizes.inputBeforeDensity,
  );
}
