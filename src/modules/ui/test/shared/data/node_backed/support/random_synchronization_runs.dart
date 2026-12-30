import 'dart:math';

import '../../../../support/random_inputs.dart';
import 'synchronization_rig.dart';
import 'synchronization_steps.dart';

const int _sequenceIterations = 10;
const int _largestStepCount = 12;

int pickRandomStepCount(Random random) {
  return 1 + random.nextInt(_largestStepCount);
}

Future<SynchronizationRig> startRigWithRandomSteps(
  Random random, {
  required SynchronizationStep firstStep,
  required List<SynchronizationStep> steps,
  required SynchronizationCheck afterEachStep,
}) async {
  final SynchronizationRig rig = SynchronizationRig.build(
    random,
    retryDelay: Duration.zero,
  );
  await performSynchronizationStep(rig, firstStep);

  await performRandomSteps(
    rig,
    steps: steps,
    stepCount: pickRandomStepCount(random),
    afterEachStep: afterEachStep,
  );
  return rig;
}

Future<void> runRandomStepSequences(
  int seed, {
  required SynchronizationStep firstStep,
  required List<SynchronizationStep> steps,
  required SynchronizationCheck afterEachStep,
}) async {
  final Random random = seededRandom(seed);

  for (int i = 0; i < _sequenceIterations; i += 1) {
    final SynchronizationRig rig = await startRigWithRandomSteps(
      random,
      firstStep: firstStep,
      steps: steps,
      afterEachStep: afterEachStep,
    );
    await rig.stop();
  }
}
