import 'dart:math';

import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/runner.dart';

import '../../../support/random_inputs.dart';
import 'runner_inputs.dart';

typedef SeededRunners = ({
  List<Runner> runners,
  FakeRunnerRepository repository,
});

typedef SeededRunnersCheck = Future<void> Function(
  Random random,
  SeededRunners seeded,
);

Future<void> checkEachNonEmptyRunnerSeeding({
  required int seed,
  required SeededRunnersCheck check,
}) async {
  final Random random = seededRandom(seed);

  for (int i = 0; i < propertyIterations; i += 1) {
    final List<Runner> runners = randomDistinctRunners(random);
    if (runners.isEmpty) {
      continue;
    }
    final FakeRunnerRepository repository = buildRunnerRepository(
      runners: runners,
      offers: null,
      problem: null,
    );
    await check(random, (runners: runners, repository: repository));
  }
}

Future<int> pauseOrResumeRandomRunners(
  Random random, {
  required SeededRunners seeded,
  required int longestSequence,
}) async {
  final int changeCount = random.nextInt(longestSequence);
  for (int change = 0; change < changeCount; change += 1) {
    final Runner runner = pickOne(random, seeded.runners);
    await pauseOrResumeRunner(random, seeded.repository, runner.deviceId);
  }
  return changeCount;
}
