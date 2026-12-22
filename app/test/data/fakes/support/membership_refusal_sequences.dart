import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import 'membership_twin_world.dart';

typedef MembershipRefusalStep = Future<bool> Function(
  Random random,
  MembershipTwinWorld world,
);

Future<void> expectSomeMembershipStepsRefused({
  required int seed,
  required int sequenceCount,
  required int longestSequence,
  required MembershipRefusalStep runStep,
}) async {
  final Random random = seededRandom(seed);
  int refusedCount = 0;

  for (int i = 0; i < sequenceCount; i += 1) {
    final MembershipTwinWorld world = await buildMembershipTwinWorld(random);
    final int stepCount = 1 + random.nextInt(longestSequence);

    for (int step = 0; step < stepCount; step += 1) {
      final bool isRefused = await runStep(random, world);
      refusedCount += isRefused ? 1 : 0;
    }
    await closeMembershipTwinWorld(world);
  }

  expect(refusedCount, greaterThan(0));
}
