import 'dart:math';

import 'package:agent_orchestration/features/agents/talk_with_agon/listenable_waiting.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';

const int _highestGoal = 5;

void main() {
  test('test_wait_until_property_ends_exactly_when_reached', () async {
    final Random random = seededRandom(90141);

    for (int i = 0; i < propertyIterations; i += 1) {
      final int goal = random.nextInt(_highestGoal);
      final ValueNotifier<int> counter = ValueNotifier<int>(0);
      bool hasEnded = false;
      final Future<void> waiting = waitUntil(
        counter,
        () => counter.value >= goal,
      ).whenComplete(() => hasEnded = true);

      for (int step = 0; step < _highestGoal; step += 1) {
        await pumpEventQueue();
        expect(hasEnded, counter.value >= goal);
        counter.value += 1;
      }
      await waiting;
      counter.dispose();
    }
  });
}
