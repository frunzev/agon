import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/theme/app_colors.dart';
import 'package:agent_orchestration/widgets/selection.dart';

final class SectionLinkLook {
  const SectionLinkLook._({
    required this.isCurrent,
    required this.color,
    required this.fontWeight,
  });

  factory SectionLinkLook.forSelection(Selection selection) {
    if (selection.isSelected) {
      return _current;
    }
    return _other;
  }

  static const SectionLinkLook _current = SectionLinkLook._(
    isCurrent: true,
    color: AppColors.action,
    fontWeight: FontWeight.w700,
  );
  static const SectionLinkLook _other = SectionLinkLook._(
    isCurrent: false,
    color: AppColors.inkMuted,
    fontWeight: FontWeight.w400,
  );

  final bool isCurrent;
  final Color color;
  final FontWeight fontWeight;
}
