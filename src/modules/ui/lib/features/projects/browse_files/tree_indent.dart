import 'dart:math';

import 'package:agent_orchestration/shared/theme/app_spacing.dart';

const double _largestIndentShare = 0.4;

double describeTreeIndent({required int depth, required double rowWidth}) {
  final double depthIndent = AppSpacing.space2 + depth * AppSpacing.space5;
  final double largestIndent = rowWidth * _largestIndentShare;
  return min(depthIndent, largestIndent);
}
