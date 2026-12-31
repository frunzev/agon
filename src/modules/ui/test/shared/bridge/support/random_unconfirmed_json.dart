import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/unconfirmed_values.dart';

import '../../../support/random_inputs.dart';

const int _mostFacts = 4;

List<Map<String, Object?>> randomUnconfirmedJson(
  Random random, {
  required int count,
}) {
  return <Map<String, Object?>>[
    for (int i = 0; i < count; i += 1)
      <String, Object?>{
        'kind': pickOne(random, UnconfirmedKind.values).wireName,
        'item_id': 'item-$i',
        'name': randomWordPhrase(random),
        'is_finished': random.nextBool(),
        'facts': <Object?>[
          for (int j = 0; j < random.nextInt(_mostFacts); j += 1)
            <String, Object?>{
              'label': randomWordPhrase(random),
              'text': randomWordPhrase(random),
            },
        ],
        'fingerprint': randomWordPhrase(random),
      },
  ];
}
