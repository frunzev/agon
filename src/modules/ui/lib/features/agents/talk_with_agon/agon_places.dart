import 'package:agent_orchestration/shared/theme/app_colors.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/layout_size.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/floating_panel_decoration.dart';
import 'package:flutter/material.dart';

const double _dockMaximumWidth = 736;
const double _popupMaximumWidth = 760;
const double _popupRadius = 30;
const double _panelWidth = 400;

class AgonDock extends StatelessWidget {
  const AgonDock({required this.child, super.key});

  final Widget child;

  @override
  Widget build(BuildContext context) {
    return Padding(
      padding: LayoutSize.of(context).isCompact
          ? const EdgeInsets.fromLTRB(
              AppSpacing.space3,
              0,
              AppSpacing.space3,
              AppSpacing.space3,
            )
          : const EdgeInsets.fromLTRB(
              AppSpacing.space6,
              0,
              AppSpacing.space6,
              AppSpacing.space5,
            ),
      child: Align(
        alignment: Alignment.bottomCenter,
        heightFactor: 1,
        child: ConstrainedBox(
          constraints: const BoxConstraints(maxWidth: _dockMaximumWidth),
          child: child,
        ),
      ),
    );
  }
}

class AgonPopup extends StatelessWidget {
  const AgonPopup({
    required this.maximumHeight,
    required this.child,
    super.key,
  });

  final double maximumHeight;
  final Widget child;

  @override
  Widget build(BuildContext context) {
    final AppColors colors = context.colors;
    final bool isCompact = LayoutSize.of(context).isCompact;

    return Padding(
      padding: isCompact
          ? const EdgeInsets.fromLTRB(
              AppSpacing.space3,
              0,
              AppSpacing.space3,
              AppSpacing.space3,
            )
          : const EdgeInsets.symmetric(
              horizontal: AppSpacing.space6,
              vertical: AppSpacing.space5,
            ),
      child: Align(
        alignment: Alignment.bottomCenter,
        heightFactor: 1,
        child: Container(
          constraints: BoxConstraints(
            maxWidth: _popupMaximumWidth,
            maxHeight: maximumHeight,
          ),
          padding: const EdgeInsets.all(AppSpacing.space3),
          decoration: buildFloatingPanelDecoration(colors).copyWith(
            color: colors.paper,
            borderRadius: BorderRadius.circular(_popupRadius),
          ),
          child: Material(type: MaterialType.transparency, child: child),
        ),
      ),
    );
  }
}

class AgonPanel extends StatelessWidget {
  const AgonPanel({required this.child, super.key});

  final Widget child;

  @override
  Widget build(BuildContext context) {
    return Container(
      width: _panelWidth,
      color: context.colors.ground,
      padding: const EdgeInsets.fromLTRB(
        AppSpacing.space1,
        AppSpacing.space4,
        AppSpacing.space3,
        AppSpacing.space3,
      ),
      child: Material(type: MaterialType.transparency, child: child),
    );
  }
}
