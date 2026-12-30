import 'dart:math';

import '../../support/hostile_texts.dart';

List<String> randomLabelsWithRepeatedEnds(Random random) {
  final String repeatedLabel = randomHostileText(random);
  return <String>[repeatedLabel, ...randomHostileTexts(random), repeatedLabel];
}
