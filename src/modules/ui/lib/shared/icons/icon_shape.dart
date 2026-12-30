import 'package:agent_orchestration/shared/theme/app_spacing.dart';

enum IconFill { outlined, filled }

sealed class IconShape {
  const IconShape();
}

final class IconPathShape extends IconShape {
  const IconPathShape(this.pathData, {this.strokeWidth = AppSizes.iconStroke});

  final String pathData;
  final double strokeWidth;
}

final class IconCircleShape extends IconShape {
  const IconCircleShape({
    required this.centerHorizontal,
    required this.centerVertical,
    required this.radius,
    this.fill = IconFill.outlined,
  });

  final double centerHorizontal;
  final double centerVertical;
  final double radius;
  final IconFill fill;
}

final class IconRectangleShape extends IconShape {
  const IconRectangleShape({
    required this.left,
    required this.top,
    required this.width,
    required this.height,
    required this.cornerRadius,
  });

  final double left;
  final double top;
  final double width;
  final double height;
  final double cornerRadius;
}
