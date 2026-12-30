import 'package:agent_orchestration/shared/theme/app_colors.dart';
import 'package:agent_orchestration/shared/theme/app_typography.dart';
import 'package:agent_orchestration/shared/widgets/selection.dart';
import 'package:flutter/widgets.dart';

final class SectionLinkLook {
  const SectionLinkLook._({
    required this.isCurrent,
    required this.textColor,
    required this.iconColor,
    required this.fontWeight,
  });

  factory SectionLinkLook.forSelection(Selection selection, AppColors colors) {
    if (selection.isSelected) {
      return SectionLinkLook._(
        isCurrent: true,
        textColor: colors.ink,
        iconColor: colors.action,
        fontWeight: AppFontWeights.bold,
      );
    }
    return SectionLinkLook._(
      isCurrent: false,
      textColor: colors.inkMuted,
      iconColor: colors.inkMuted,
      fontWeight: AppFontWeights.regular,
    );
  }

  final bool isCurrent;
  final Color textColor;
  final Color iconColor;
  final FontWeight fontWeight;
}
