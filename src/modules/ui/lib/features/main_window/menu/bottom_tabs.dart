import 'package:agent_orchestration/features/main_window/menu/count_badge.dart';
import 'package:agent_orchestration/features/main_window/menu/section_link_look.dart';
import 'package:agent_orchestration/shared/icons/app_icon.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/selection.dart';
import 'package:flutter/material.dart';

class BottomTabs extends StatelessWidget {
  const BottomTabs({
    required this.currentSection,
    required this.pendingApprovalCount,
    required this.onSectionSelected,
    super.key,
  });

  final AppSection currentSection;
  final int pendingApprovalCount;
  final ValueChanged<AppSection> onSectionSelected;

  @override
  Widget build(BuildContext context) {
    final AppSection currentTab = findBottomTabFor(currentSection);

    return Container(
      decoration: BoxDecoration(
        color: context.colors.ground,
        border: Border(top: BorderSide(color: context.colors.line)),
      ),
      child: SafeArea(
        top: false,
        child: Row(
          children: <Widget>[
            for (final AppSection section in bottomTabSections)
              Expanded(
                child: _BottomTab(
                  section: section,
                  selection: section == currentTab
                      ? Selection.selected
                      : Selection.unselected,
                  pendingCount: section == AppSection.approvals
                      ? pendingApprovalCount
                      : 0,
                  onSelected: onSectionSelected,
                ),
              ),
          ],
        ),
      ),
    );
  }
}

class _BottomTab extends StatelessWidget {
  const _BottomTab({
    required this.section,
    required this.selection,
    required this.pendingCount,
    required this.onSelected,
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

    return Semantics(
      selected: look.isCurrent,
      button: true,
      child: InkWell(
        onTap: () => onSelected(section),
        mouseCursor: WidgetStateMouseCursor.clickable,
        child: Stack(
          clipBehavior: Clip.none,
          children: <Widget>[
            Padding(
              padding: const EdgeInsets.symmetric(vertical: AppSpacing.space2),
              child: Column(
                mainAxisSize: MainAxisSize.min,
                children: <Widget>[
                  Center(child: AppIcon(section.icon, color: look.iconColor)),
                  const SizedBox(height: AppSpacing.space1),
                  Text(
                    section.label,
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: context.textStyles.caption.copyWith(
                      color: look.textColor,
                      fontWeight: look.fontWeight,
                    ),
                  ),
                ],
              ),
            ),
            if (pendingCount > 0)
              Positioned(
                top: AppSpacing.space1,
                left: 0,
                right: 0,
                child: Row(
                  children: <Widget>[
                    const Spacer(),
                    Expanded(
                      child: Padding(
                        padding: const EdgeInsets.only(
                          left: AppSpacing.space2,
                        ),
                        child: Align(
                          alignment: Alignment.centerLeft,
                          child: CountBadge(pendingCount),
                        ),
                      ),
                    ),
                  ],
                ),
              ),
          ],
        ),
      ),
    );
  }
}
