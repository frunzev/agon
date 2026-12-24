import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/theme/app_typography.dart';
import 'package:agent_orchestration/theme/dense_font_size.dart';
import 'package:agent_orchestration/theme/layout_density.dart';

EdgeInsets singleLineFieldPaddingFor(LayoutDensity layoutDensity) {
  final double bodyFontSize = fontSizeForDensity(
    regularFontSize: AppFontSizes.body,
    layoutDensity: layoutDensity,
  );
  final double bodyLineHeight = bodyFontSize * AppLineHeights.body;
  final double fieldHeight =
      AppSizes.controlHeightFor(layoutDensity) + AppSpacing.space1;
  final double verticalPadding = (fieldHeight - bodyLineHeight) / 2;

  return EdgeInsets.symmetric(
    horizontal: AppSpacing.space3,
    vertical: verticalPadding,
  );
}
