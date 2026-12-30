import 'dart:math';

import '../../../../shared/bridge/support/hostile_texts.dart';

const int _mostNames = 4;

List<String> randomNames(Random random) {
  return <String>[
    for (int count = random.nextInt(_mostNames); count > 0; count -= 1)
      'x${randomHostileText(random)}',
  ];
}
