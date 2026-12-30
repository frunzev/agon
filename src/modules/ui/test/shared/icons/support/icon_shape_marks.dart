import 'package:agent_orchestration/shared/icons/icon_shape.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';

bool isFilledShape(IconShape shape) {
  return shape is IconCircleShape && shape.fill == IconFill.filled;
}

double strokeWidthOf(IconShape shape) {
  return shape is IconPathShape ? shape.strokeWidth : AppSizes.iconStroke;
}
