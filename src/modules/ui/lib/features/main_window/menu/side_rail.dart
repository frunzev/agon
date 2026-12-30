import 'package:agent_orchestration/features/main_window/menu/rail_link.dart';
import 'package:agent_orchestration/features/main_window/menu/rail_workspace_header.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/selection.dart';
import 'package:flutter/material.dart';

class SideRail extends StatelessWidget {
  const SideRail({
    required this.workspaceName,
    required this.deviceName,
    required this.currentSection,
    required this.pendingApprovalCount,
    required this.onSectionSelected,
    required this.onWorkspacePressed,
    super.key,
  });

  final String workspaceName;
  final String deviceName;
  final AppSection currentSection;
  final int pendingApprovalCount;
  final ValueChanged<AppSection> onSectionSelected;
  final VoidCallback onWorkspacePressed;

  @override
  Widget build(BuildContext context) {
    return Semantics(
      label: 'Main',
      container: true,
      child: Container(
        width: AppSizes.railWidth,
        padding: const EdgeInsets.symmetric(
          horizontal: AppSpacing.space2,
          vertical: AppSpacing.space3,
        ),
        color: context.colors.ground,
        child: Material(
          type: MaterialType.transparency,
          child: SingleChildScrollView(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: <Widget>[
                RailWorkspaceHeader(
                  workspaceName: workspaceName,
                  deviceName: deviceName,
                  onPressed: onWorkspacePressed,
                ),
                for (final RailGroup group in railGroups)
                  ..._buildGroup(context, group),
              ],
            ),
          ),
        ),
      ),
    );
  }

  List<Widget> _buildGroup(BuildContext context, RailGroup group) {
    final String? label = group.label;

    return <Widget>[
      if (label != null)
        Padding(
          padding: const EdgeInsets.fromLTRB(
            AppSpacing.space3,
            AppSpacing.space4,
            AppSpacing.space3,
            AppSpacing.space1,
          ),
          child: Text(
            label,
            style: context.textStyles.caption.copyWith(
              color: context.colors.inkMuted,
            ),
          ),
        ),
      for (final AppSection section in group.sections)
        RailLink(
          section: section,
          selection: section == currentSection
              ? Selection.selected
              : Selection.unselected,
          pendingCount: section == AppSection.approvals
              ? pendingApprovalCount
              : 0,
          onSelected: onSectionSelected,
        ),
    ];
  }
}
