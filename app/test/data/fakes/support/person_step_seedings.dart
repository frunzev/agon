import 'dart:math';

import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/person_step.dart';

import '../../../support/random_inputs.dart';
import 'person_step_inputs.dart';
import 'person_step_rigs.dart';

typedef SeededStepRigCheck = Future<void> Function(
  Random random,
  List<OpenPersonStep> seeded,
  PersonStepRig rig,
);

Future<void> checkEachNonEmptyStepSeeding({
  required int seed,
  required SeededStepRigCheck check,
}) async {
  final Random random = seededRandom(seed);

  for (int i = 0; i < propertyIterations; i += 1) {
    final List<OpenPersonStep> seeded = randomOpenSteps(random);
    if (seeded.isEmpty) {
      continue;
    }
    final PersonStepRig rig = buildPersonStepRig(random, seeded);
    await check(random, seeded, rig);
  }
}

typedef CancelledStepRig = ({
  List<OpenPersonStep> seeded,
  PersonStepRig rig,
  Set<RunId> cancelled,
});

Future<CancelledStepRig> seedRigWithCancelledRuns(Random random) async {
  final List<OpenPersonStep> seeded = randomOpenSteps(random);
  final PersonStepRig rig = buildPersonStepRig(random, seeded);
  final Set<RunId> cancelled = pickRandomRuns(random, listStepRunIds(seeded));
  for (final RunId runId in cancelled) {
    await rig.taskRepository.cancelRun(runId);
  }
  return (seeded: seeded, rig: rig, cancelled: cancelled);
}

final class StepRunToggler {
  StepRunToggler({required this.seeded, required this.rig});

  final List<OpenPersonStep> seeded;
  final PersonStepRig rig;
  Set<RunId> cancelled = <RunId>{};

  Future<void> toggle(Random random) async {
    cancelled = await toggleRandomRun(
      random: random,
      taskRepository: rig.taskRepository,
      runIds: listStepRunIds(seeded),
      cancelledRunIds: cancelled,
    );
  }
}
