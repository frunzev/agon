import 'package:agent_orchestration/shared/theme/app_colors.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/app_typography.dart';
import 'package:flutter/widgets.dart';

enum SelectLook {
  field(
    horizontalPadding: AppSpacing.space3,
    gap: AppSpacing.space2,
    rowSize: MainAxisSize.max,
  ),
  soft(
    horizontalPadding: AppSpacing.space3,
    gap: AppSpacing.space2,
    rowSize: MainAxisSize.min,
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
      SelectLook.field || SelectLook.soft => colors.softFill,
      SelectLook.filter => colors.filterFill,
      SelectLook.quiet => AppColors.transparent,
    };
  }

  Color activeFillIn(AppColors colors) {
    return switch (this) {
      SelectLook.field ||
      SelectLook.soft ||
      SelectLook.filter => colors.softFillHovered,
      SelectLook.quiet => colors.sunken,
    };
  }

  Color textIn(AppColors colors) {
    return switch (this) {
      SelectLook.field || SelectLook.soft => colors.ink,
      SelectLook.filter || SelectLook.quiet => colors.inkMuted,
    };
  }

  TextStyle textStyleIn(AppTextStyles textStyles) {
    return switch (this) {
      SelectLook.field || SelectLook.soft => textStyles.body,
      SelectLook.filter || SelectLook.quiet => textStyles.small,
    };
  }
}
