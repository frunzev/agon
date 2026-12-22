import 'dart:math';

import 'package:agent_orchestration/data/models/library.dart';

import '../../../support/random_inputs.dart';
import 'rule_inputs.dart';

typedef SeededRulePick = ({CountedRules counted, Rule rule});

Iterable<CountedRules> generateNonEmptyCountedRules(Random random) sync* {
  for (int i = 0; i < propertyIterations; i += 1) {
    final List<Rule> seeded = randomSeededRules(random);
    if (seeded.isEmpty) {
      continue;
    }

    yield buildCountedRules(random, seeded);
  }
}

Iterable<SeededRulePick> generateSeededRulePicks(Random random) sync* {
  for (final CountedRules counted in generateNonEmptyCountedRules(random)) {
    final Rule picked = pickOne(random, counted.seeded);
    yield (counted: counted, rule: picked);
  }
}
