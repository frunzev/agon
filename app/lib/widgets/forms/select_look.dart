import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/theme/app_colors.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/theme/app_typography.dart';

enum SelectLook {
  field(
    horizontalPadding: AppSpacing.space3,
    gap: AppSpacing.space2,
    rowSize: MainAxisSize.max,
  ),
  filter(
    horizontalPadding: AppSpacing.space2,
    gap: AppSpacing.space1,
    rowSize: MainAxisSize.min,
  ),
  quiet(
    horizontalPadding: AppSpacing.space2,
    gap: AppSpacing.space1,
    rowSize: MainAxisSize.min,
  );

  SelectLook({
    required this.horizontalPadding,
    required this.gap,
    required this.rowSize,
  });

  final double horizontalPadding;
  final double gap;
  final MainAxisSize rowSize;

  Color fillIn(AppColors colors) {
    return switch (this) {
      SelectLook.field => colors.softFill,
      SelectLook.filter => colors.filterFill,
      SelectLook.quiet => AppColors.transparent,
    };
  }

  Color activeFillIn(AppColors colors) {
    return switch (this) {
      SelectLook.field || SelectLook.filter => colors.softFillHovered,
      SelectLook.quiet => colors.sunken,
    };
  }

  Color textIn(AppColors colors) {
    return switch (this) {
      SelectLook.field => colors.ink,
      SelectLook.filter || SelectLook.quiet => colors.inkMuted,
    };
  }

  TextStyle textStyleIn(AppTextStyles textStyles) {
    return switch (this) {
      SelectLook.field => textStyles.body,
      SelectLook.filter || SelectLook.quiet => textStyles.small,
    };
  }
}
