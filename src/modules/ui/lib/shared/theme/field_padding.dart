import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/app_typography.dart';
import 'package:agent_orchestration/shared/theme/dense_font_size.dart';
import 'package:agent_orchestration/shared/theme/layout_density.dart';
import 'package:flutter/widgets.dart';

const double searchWordsInset =
    AppSpacing.space6 + AppSpacing.space1 + AppBorders.thin;

double fieldHeightFor(LayoutDensity layoutDensity) {
  return AppSizes.controlHeightFor(layoutDensity) + AppSpacing.space1;
}

EdgeInsets singleLineFieldPaddingFor(LayoutDensity layoutDensity) {
  final double bodyFontSize = fontSizeForDensity(
    regularFontSize: AppFontSizes.body,
    layoutDensity: layoutDensity,
  );
  final double bodyLineHeight = bodyFontSize * AppLineHeights.body;
  final double verticalPadding =
      (fieldHeightFor(layoutDensity) - bodyLineHeight) / 2;

  return EdgeInsets.symmetric(
    horizontal: AppSpacing.space3,
    vertical: verticalPadding,
  );
}
