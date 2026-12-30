import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import '../../../../support/random_inputs.dart';

typedef RaceStepTaker<Race, Step> = void Function(
  Random random,
  Race race,
  Step step,
);

Future<void> takeRandomRaceSteps<Race, Step>(
  Random random, {
  required Race race,
  required List<Step> steps,
  required int longestRace,
  required RaceStepTaker<Race, Step> takeStep,
}) async {
  final int stepCount = 1 + random.nextInt(longestRace);
  for (int step = 0; step < stepCount; step += 1) {
    takeStep(random, race, pickOne(random, steps));
    await pumpEventQueue();
  }
}
