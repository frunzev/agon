import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/layout_density.dart';
import 'package:agent_orchestration/shared/widgets/app_button_style.dart';
import 'package:flutter/widgets.dart';

enum IconButtonShape {
  wide,
  square,
  round,
  panelHead;

  Size minimumSizeFor(LayoutDensity layoutDensity) {
    final double controlHeight = AppSizes.controlHeightFor(layoutDensity);
    return switch (this) {
      IconButtonShape.wide => Size(0, controlHeight),
      IconButtonShape.square ||
      IconButtonShape.round => Size.square(controlHeight),
      IconButtonShape.panelHead => const Size.square(
        AppSizes.controlHeightCompact,
      ),
    };
  }

  EdgeInsets paddingFor(LayoutDensity layoutDensity) {
    return switch (this) {
      IconButtonShape.wide => buttonPaddingFor(layoutDensity),
      _ => EdgeInsets.zero,
    };
  }

  double get cornerRadius {
    return switch (this) {
      IconButtonShape.round => AppRadii.pill,
      _ => AppRadii.control,
    };
  }
}
