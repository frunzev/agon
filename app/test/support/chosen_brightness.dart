import 'dart:ui';

import 'package:agent_orchestration/data/models/appearance.dart';

Brightness findChosenBrightness(
  Appearance chosen, {
  required Brightness ofDevice,
}) {
  return switch (chosen) {
    Appearance.dark => Brightness.dark,
    Appearance.light => Brightness.light,
    Appearance.sameAsDevice => ofDevice,
  };
}
