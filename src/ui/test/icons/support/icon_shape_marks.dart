import 'package:agent_orchestration/icons/icon_shape.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';

bool isFilledShape(IconShape shape) {
  return shape is IconCircleShape && shape.fill == IconFill.filled;
}

double strokeWidthOf(IconShape shape) {
  return shape is IconPathShape ? shape.strokeWidth : AppSizes.iconStroke;
}
