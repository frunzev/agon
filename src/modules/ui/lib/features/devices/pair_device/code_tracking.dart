import 'package:agent_orchestration/shared/theme/app_typography.dart';
import 'package:flutter/painting.dart';

double codeLetterSpacingFor({
  required TextScaler textScaler,
  required double fontSize,
}) {
  final double shownFontSize = textScaler.scale(fontSize);
  return shownFontSize * AppTracking.codeEm;
}
