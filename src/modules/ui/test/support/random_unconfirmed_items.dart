import 'dart:math';

import 'package:agent_orchestration/shared/data/models/unconfirmed_item.dart';

import 'random_inputs.dart';

const int _mostFacts = 5;

UnconfirmedItem randomUnconfirmedItem(Random random, int number) {
  return UnconfirmedItem(
    kind: pickOne(random, UnconfirmedKind.values),
    itemId: 'item-$number',
    name: 'item $number ${randomWordPhrase(random)}',
    isFinished: random.nextBool(),
    facts: <UnconfirmedFact>[
      for (int i = 0; i < 1 + random.nextInt(_mostFacts); i += 1)
        UnconfirmedFact(
          label: 'Fact $number $i',
          text: randomWordPhrase(random),
        ),
    ],
    fingerprint: 'fingerprint-$number',
  );
}

List<UnconfirmedItem> randomUnconfirmedItems(
  Random random, {
  required int count,
}) {
  return <UnconfirmedItem>[
    for (int i = 0; i < count; i += 1) randomUnconfirmedItem(random, i),
  ];
}
