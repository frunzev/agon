import 'dart:math';

import 'package:agent_orchestration/shared/bridge/node/growing_delay.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';

const int _firstSeed = 8614000;
const int _iterations = 200;
const int _longestMilliseconds = 120000;
const int _mostDelays = 12;
const Duration _firstDelay = Duration(seconds: 1);

GrowingDelay _randomGrowingDelay(Random random) {
  return GrowingDelay(
    longest: Duration(milliseconds: random.nextInt(_longestMilliseconds)),
  );
}

void _expectDoublingUpToTheLongest(GrowingDelay growingDelay, int count) {
  Duration doubled = _firstDelay;
  for (int i = 0; i < count; i += 1) {
    final Duration longest = growingDelay.longest;
    final Duration expected = doubled < longest ? doubled : longest;
    expect(growingDelay.takeNext(), expected);
    doubled *= 2;
  }
}

void main() {
  test('test_take_next_property_doubles_up_to_the_longest', () {
    final Random random = seededRandom(_firstSeed);

    for (int i = 0; i < _iterations; i += 1) {
      _expectDoublingUpToTheLongest(
        _randomGrowingDelay(random),
        random.nextInt(_mostDelays),
      );
    }
  });

  test('test_start_over_property_begins_with_the_first_delay_again', () {
    final Random random = seededRandom(_firstSeed + 1);

    for (int i = 0; i < _iterations; i += 1) {
      final GrowingDelay growingDelay = _randomGrowingDelay(random);
      final int delaysBefore = random.nextInt(_mostDelays);
      for (int delay = 0; delay < delaysBefore; delay += 1) {
        growingDelay.takeNext();
      }

      growingDelay.startOver();

      _expectDoublingUpToTheLongest(growingDelay, random.nextInt(_mostDelays));
    }
  });
}
