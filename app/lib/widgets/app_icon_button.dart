import 'package:flutter/material.dart';

import 'package:agent_orchestration/icons/app_icon.dart';
import 'package:agent_orchestration/icons/app_icon_kind.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/theme/layout_density.dart';
import 'package:agent_orchestration/widgets/app_button_style.dart';

class AppIconButton extends StatelessWidget {
  const AppIconButton.secondary({
    required this.label,
    required this.icon,
    required this.onPressed,
    super.key,
  }) : tone = ButtonTone.secondary;

  const AppIconButton.quiet({
    required this.label,
    required this.icon,
    required this.onPressed,
    super.key,
  }) : tone = ButtonTone.quiet;

  const AppIconButton.pressed({
    required this.label,
    required this.icon,
    required this.onPressed,
    super.key,
  }) : tone = ButtonTone.pressed;

  final String label;
  final AppIconKind icon;
  final VoidCallback? onPressed;
  final ButtonTone tone;

  @override
  Widget build(BuildContext context) {
    final LayoutDensity layoutDensity = LayoutDensity.of(context);
    final double extent = AppSizes.controlHeightFor(layoutDensity);

    return Tooltip(
      message: label,
      excludeFromSemantics: true,
      child: Semantics(
        label: label,
        child: TextButton(
          onPressed: onPressed,
          style: buildAppButtonStyle(
            context,
            tone: tone,
            padding: EdgeInsets.zero,
            minimumSize: Size.square(extent),
          ),
          child: AppIcon(icon),
        ),
      ),
    );
  }
}
