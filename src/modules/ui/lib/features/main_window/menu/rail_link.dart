import 'package:agent_orchestration/features/main_window/menu/count_badge.dart';
import 'package:agent_orchestration/features/main_window/menu/section_link_look.dart';
import 'package:agent_orchestration/shared/icons/app_icon.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:agent_orchestration/shared/theme/app_colors.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/layout_density.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/selection.dart';
import 'package:flutter/material.dart';

class RailLink extends StatelessWidget {
  const RailLink({
    required this.section,
    required this.selection,
    required this.pendingCount,
    required this.onSelected,
    super.key,
  });

  final AppSection section;
  final Selection selection;
  final int pendingCount;
  final ValueChanged<AppSection> onSelected;

  @override
  Widget build(BuildContext context) {
    final SectionLinkLook look = SectionLinkLook.forSelection(
      selection,
      context.colors,
    );
    final TextStyle style = context.textStyles.body.copyWith(
      color: look.textColor,
      fontWeight: look.fontWeight,
    );

    return Semantics(
      selected: look.isCurrent,
      button: true,
      child: Material(
        color: look.isCurrent
            ? context.colors.actionTint
            : AppColors.transparent,
        borderRadius: BorderRadius.circular(AppRadii.control),
        child: InkWell(
          onTap: () => onSelected(section),
          mouseCursor: WidgetStateMouseCursor.clickable,
          borderRadius: BorderRadius.circular(AppRadii.control),
          child: Container(
            constraints: BoxConstraints(
              minHeight: AppSizes.controlHeightFor(LayoutDensity.of(context)),
            ),
            padding: const EdgeInsets.symmetric(
              horizontal: AppSpacing.space3,
              vertical: AppSpacing.space1,
            ),
            child: Row(
              children: <Widget>[
                AppIcon(section.icon, color: look.iconColor),
                const SizedBox(width: AppSpacing.space3),
                Expanded(child: Text(section.label, style: style)),
                if (pendingCount > 0) CountBadge(pendingCount),
              ],
            ),
          ),
        ),
      ),
    );
  }
}
