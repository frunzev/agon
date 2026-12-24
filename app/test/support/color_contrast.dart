import 'dart:math';

import 'package:flutter/painting.dart';

const double leastTextContrast = 4.5;
const double _flare = 0.05;

double measureContrast(Color first, Color second) {
  final double firstLight = first.computeLuminance() + _flare;
  final double secondLight = second.computeLuminance() + _flare;
  return max(firstLight, secondLight) / min(firstLight, secondLight);
}
