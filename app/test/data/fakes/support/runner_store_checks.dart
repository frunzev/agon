import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/runner.dart';

import '../../../support/random_inputs.dart';
import 'notification_counter.dart';
import 'runner_inputs.dart';
import 'seeded_runner_repositories.dart';

const int _longestChangeSequence = 12;

Future<void> checkResumeUndoesAPause(
  Random random,
  SeededRunners seeded,
) async {
  final Runner before = pickOne(random, seeded.runners);

  await seeded.repository.pauseRunner(before.deviceId);
  final Runner resumed = await seeded.repository.resumeRunner(before.deviceId);

  expect(describeRunner(resumed), describeRunner(before.asAcceptingNewRuns()));
}

Future<void> checkNotifiesOncePerChange(
  Random random,
  SeededRunners seeded,
) async {
  final NotificationCounter counter = NotificationCounter();
  seeded.repository.addListener(counter.record);

  final int changeCount = await pauseOrResumeRandomRunners(
    random,
    seeded: seeded,
    longestSequence: _longestChangeSequence,
  );

  expect(counter.count, changeCount);
}

Future<void> checkReturnsWhatItStores(
  Random random,
  SeededRunners seeded,
) async {
  final FakeRunnerRepository repository = seeded.repository;
  final DeviceId deviceId = pickOne(random, seeded.runners).deviceId;

  final Runner returned = await pauseOrResumeRunner(
    random,
    repository,
    deviceId,
  );

  expect(repository.findRunner(deviceId), same(returned));
  final int sameDeviceCount = repository
      .listRunners()
      .where((Runner runner) => runner.deviceId == deviceId)
      .length;
  expect(sameDeviceCount, 1);
}
