import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/icons/app_icon_kind.dart';
import 'package:agent_orchestration/icons/app_icon_painter.dart';
import 'package:agent_orchestration/icons/spinning_box.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/theme/layout_density.dart';
import 'package:agent_orchestration/theme/theme_context.dart';

enum AppIconSize {
  regular,
  small,
  menu,
  chevron;

  double extentFor(LayoutDensity layoutDensity) {
    return switch (this) {
      AppIconSize.regular => AppSizes.iconFor(layoutDensity),
      AppIconSize.small => AppSizes.iconSmall,
      AppIconSize.menu => AppSizes.iconMenu,
      AppIconSize.chevron => AppSizes.iconChevron,
    };
  }
}

class AppIcon extends StatelessWidget {
  const AppIcon(
    this.kind, {
    super.key,
    this.size = AppIconSize.regular,
    this.color,
  });

  final AppIconKind kind;
  final AppIconSize size;
  final Color? color;

  @override
  Widget build(BuildContext context) {
    final Color inheritedColor =
        DefaultTextStyle.of(context).style.color ?? context.colors.ink;
    final double extent = size.extentFor(LayoutDensity.of(context));
    final Widget paintedIcon = CustomPaint(
      size: Size.square(extent),
      painter: AppIconPainter(kind: kind, color: color ?? inheritedColor),
    );

    if (kind == AppIconKind.spinner) {
      return ExcludeSemantics(child: SpinningBox(child: paintedIcon));
    }

    return ExcludeSemantics(child: paintedIcon);
  }
}
