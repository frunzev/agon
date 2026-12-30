import 'package:agent_orchestration/shared/icons/app_icon.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/layout_density.dart';
import 'package:agent_orchestration/shared/widgets/app_button_style.dart';
import 'package:flutter/material.dart';

class AppButton extends StatelessWidget {
  const AppButton.secondary({
    required this.label,
    required this.onPressed,
    super.key,
    this.icon,
  }) : tone = ButtonTone.secondary;

  const AppButton.primary({
    required this.label,
    required this.onPressed,
    super.key,
    this.icon,
  }) : tone = ButtonTone.primary;

  const AppButton.danger({
    required this.label,
    required this.onPressed,
    super.key,
    this.icon,
  }) : tone = ButtonTone.danger;

  const AppButton.quiet({
    required this.label,
    required this.onPressed,
    super.key,
    this.icon,
  }) : tone = ButtonTone.quiet;

  const AppButton.pressed({
    required this.label,
    required this.onPressed,
    super.key,
    this.icon,
  }) : tone = ButtonTone.pressed;

  final String label;
  final VoidCallback? onPressed;
  final AppIconKind? icon;
  final ButtonTone tone;

  @override
  Widget build(BuildContext context) {
    final LayoutDensity layoutDensity = LayoutDensity.of(context);
    final double minimumHeight = AppSizes.controlHeightFor(layoutDensity);
    final AppIconKind? iconKind = icon;

    return TextButton(
      onPressed: onPressed,
      style: buildAppButtonStyle(
        context,
        tone: tone,
        padding: buttonPaddingFor(layoutDensity),
        minimumSize: Size(0, minimumHeight),
      ),
      child: Row(
        mainAxisSize: MainAxisSize.min,
        children: <Widget>[
          if (iconKind != null) AppIcon(iconKind),
          if (iconKind != null) const SizedBox(width: AppSpacing.space2),
          Flexible(child: Text(label, textAlign: TextAlign.center)),
        ],
      ),
    );
  }
}
