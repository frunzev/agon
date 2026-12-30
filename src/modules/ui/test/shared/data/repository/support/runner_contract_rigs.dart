import 'dart:math';

import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/repository/runner_repository.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../../support/fakes.dart';
import '../../../../support/random_inputs.dart';
import '../../../../support/runner_memberships.dart';
import '../../../../support/screens/planned_refusal.dart';
import '../../../../support/screens/refusing_work_repositories.dart';
import '../../node_backed/support/runner_repository_rig.dart';
import 'named_step_outcomes.dart';

const String runnerKind = 'runner';
const int runnerSequenceIterations = 10;
const int _longestSequence = 6;
const int _missingRunnerOdds = 5;

typedef NamedRunnerRepository = ({String name, RunnerRepository repository});

typedef RunnerStep = Future<Object?> Function(RunnerRepository repository);

typedef RunnerStepOutcome = ({String name, Object? failure});

typedef RunnerContractWorld = ({
  RunnerRig rig,
  List<NamedRunnerRepository> implementations,
});

typedef ListedRunnerWorld = ({RunnerContractWorld world, DeviceId deviceId});

FakeRunnerRepository _copyIntoFake(RunnerRepository loaded) {
  return buildMemberRunnerRepository(
    runners: loaded.listRunners(),
    offers: loaded.findThisDeviceOffers(),
    problem: loaded.findThisRunnerProblem(),
  );
}

Future<RunnerContractWorld> buildRunnerContractWorld(Random random) async {
  final RunnerRig rig = buildRunnerRig(random);
  await rig.repository.load();
  return (
    rig: rig,
    implementations: <NamedRunnerRepository>[
      (name: 'fake', repository: _copyIntoFake(rig.repository)),
      (name: 'node backed', repository: rig.repository),
      (
        name: 'refusing double',
        repository: RefusingRunnerRepository(
          stored: _copyIntoFake(rig.repository),
          refusal: PlannedRefusal(),
        ),
      ),
    ],
  );
}

String describeRunner(Runner runner) {
  return '${runner.deviceId.value} ${runner.acceptingNewRuns} '
      '${runner.online} ${runner.slotsBusy}/${runner.slotsTotal} '
      '${runner.labels} ${runner.offers} ${runner.link}';
}

List<String> describeRunners(RunnerRepository repository) {
  return <String>[
    for (final Runner runner in repository.listRunners())
      describeRunner(runner),
  ];
}

String describeThisDevice(RunnerRepository repository) {
  final List<PlaceOffer>? offers = repository.findThisDeviceOffers();
  final List<String>? offerTexts = offers == null
      ? null
      : <String>[
          for (final PlaceOffer offer in offers)
            '${offer.place.name}:${offer.problem}',
        ];
  return '$offerTexts ${repository.findThisRunnerProblem()}';
}

void expectRunnersAgree(RunnerContractWorld world) {
  final RunnerRepository first = world.implementations.first.repository;
  for (final NamedRunnerRepository implementation in world.implementations) {
    expect(
      describeRunners(implementation.repository),
      orderedEquals(describeRunners(first)),
      reason: implementation.name,
    );
    expect(
      describeThisDevice(implementation.repository),
      describeThisDevice(first),
      reason: implementation.name,
    );
  }
}

DeviceId pickRunnerId(Random random, RunnerContractWorld world) {
  final List<String> stored = world.rig.node.device.runners.keys.toList();
  if (stored.isEmpty || random.nextInt(_missingRunnerOdds) == 0) {
    return DeviceId('missing-${randomText(random)}');
  }
  return DeviceId(pickOne(random, stored));
}

DeviceId? pickListedRunnerId(Random random, RunnerContractWorld world) {
  final List<Runner> listed = world.rig.repository.listRunners();
  if (listed.isEmpty) {
    return null;
  }
  return pickOne(random, listed).deviceId;
}

List<AgentPlace> randomChosenPlaces(Random random) {
  return <AgentPlace>[
    for (final AgentPlace place in AgentPlace.values)
      if (random.nextBool()) place,
  ];
}

Future<List<RunnerStepOutcome>> runOnRunnerRepositories(
  RunnerContractWorld world,
  RunnerStep step,
) {
  return runOnNamedRepositories(world.implementations, step);
}

const ExpectSameNamedOutcome expectSameRunnerOutcome = expectSameNamedOutcome;

Future<void> runRandomRunnerStep(
  Random random,
  RunnerContractWorld world,
) async {
  final DeviceId deviceId = pickRunnerId(random, world);
  final List<AgentPlace> places = randomChosenPlaces(random);
  final List<({String label, RunnerStep step})> steps =
      <({String label, RunnerStep step})>[
        (
          label: 'pause ${deviceId.value}',
          step: (RunnerRepository runners) => runners.pauseRunner(deviceId),
        ),
        (
          label: 'resume ${deviceId.value}',
          step: (RunnerRepository runners) => runners.resumeRunner(deviceId),
        ),
        (
          label: 'choose $places',
          step: (RunnerRepository runners) =>
              runners.chooseAgentOffers(places),
        ),
      ];
  final ({String label, RunnerStep step}) chosen = pickOne(random, steps);
  final List<RunnerStepOutcome> outcomes = await runOnRunnerRepositories(
    world,
    chosen.step,
  );
  expectSameRunnerOutcome(outcomes, label: chosen.label);
}

Future<RunnerContractWorld> buildRunnerWorldAfterRandomSteps(
  Random random,
) async {
  final RunnerContractWorld world = await buildRunnerContractWorld(random);
  final int stepCount = random.nextInt(_longestSequence);
  for (int step = 0; step < stepCount; step += 1) {
    await runRandomRunnerStep(random, world);
  }
  return world;
}

Future<ListedRunnerWorld?> openListedRunnerWorld(Random random) async {
  final RunnerContractWorld world = await buildRunnerWorldAfterRandomSteps(
    random,
  );
  final DeviceId? deviceId = pickListedRunnerId(random, world);
  if (deviceId == null) {
    closeRunnerContractWorld(world);
    return null;
  }
  return (world: world, deviceId: deviceId);
}

void closeRunnerContractWorld(RunnerContractWorld world) {
  closeRunnerRig(world.rig);
}
