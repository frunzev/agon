import 'package:agent_orchestration/shared/icons/app_icon.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/theme/layout_density.dart';
import 'package:agent_orchestration/shared/widgets/app_button_style.dart';
import 'package:agent_orchestration/shared/widgets/icon_button_shape.dart';
import 'package:flutter/material.dart';

class AppIconButton extends StatelessWidget {
  const AppIconButton.secondary({
    required this.label,
    required this.icon,
    required this.onPressed,
    super.key,
  }) : tone = ButtonTone.secondary,
       shape = IconButtonShape.wide;

  const AppIconButton.pressed({
    required this.label,
    required this.icon,
    required this.onPressed,
    super.key,
  }) : tone = ButtonTone.pressed,
       shape = IconButtonShape.wide;

  const AppIconButton.wideQuiet({
    required this.label,
    required this.icon,
    required this.onPressed,
    super.key,
  }) : tone = ButtonTone.quiet,
       shape = IconButtonShape.wide;

  const AppIconButton.quiet({
    required this.label,
    required this.icon,
    required this.onPressed,
    super.key,
  }) : tone = ButtonTone.quiet,
       shape = IconButtonShape.square;

  const AppIconButton.roundQuiet({
    required this.label,
    required this.icon,
    required this.onPressed,
    super.key,
  }) : tone = ButtonTone.quiet,
       shape = IconButtonShape.round;

  const AppIconButton.roundPressed({
    required this.label,
    required this.icon,
    required this.onPressed,
    super.key,
  }) : tone = ButtonTone.pressed,
       shape = IconButtonShape.round;

  const AppIconButton.panelHead({
    required this.label,
    required this.icon,
    required this.onPressed,
    super.key,
  }) : tone = ButtonTone.quiet,
       shape = IconButtonShape.panelHead;

  final String label;
  final AppIconKind icon;
  final VoidCallback? onPressed;
  final ButtonTone tone;
  final IconButtonShape shape;

  @override
  Widget build(BuildContext context) {
    final LayoutDensity layoutDensity = LayoutDensity.of(context);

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
            padding: shape.paddingFor(layoutDensity),
            minimumSize: shape.minimumSizeFor(layoutDensity),
            cornerRadius: shape.cornerRadius,
          ),
          child: AppIcon(icon),
        ),
      ),
    );
  }
}
