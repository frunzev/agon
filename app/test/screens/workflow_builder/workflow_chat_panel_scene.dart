import 'dart:math';

import '../../support/random_inputs.dart';
import '../../support/widget_harness.dart';

double randomPanelWidth(Random random) {
  return randomWidth(random, least: narrowestWidth, most: widestWidth);
}
