import 'dart:math';

import '../../../support/random_inputs.dart';
import 'hostile_texts.dart';

List<String> randomHostilePatternsWithRepeats(Random random) {
  final List<String> patterns = randomHostileTexts(random);
  if (patterns.isNotEmpty && random.nextBool()) {
    patterns.add(pickOne(random, patterns));
  }
  return patterns;
}
