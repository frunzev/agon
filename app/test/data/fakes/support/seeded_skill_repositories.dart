import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/library.dart';

import '../../../support/random_inputs.dart';
import 'notification_counter.dart';
import 'skill_inputs.dart';

const int _singleSkillIterations = propertyIterations ~/ 4;

typedef SeededSkillsCheck = Future<void> Function(
  Random random,
  List<Skill> seeded,
  FakeSkillRepository repository,
);

Future<void> checkEachNonEmptySkillSeeding({
  required int seed,
  required SeededSkillsCheck check,
}) async {
  final Random random = seededRandom(seed);

  for (int i = 0; i < propertyIterations; i += 1) {
    final List<Skill> seeded = randomSeededSkills(random);
    if (seeded.isEmpty) {
      continue;
    }
    final FakeSkillRepository repository = buildSkillRepository(seeded);
    await check(random, seeded, repository);
  }
}

typedef SingleSkillCheck = Future<void> Function(
  Random random,
  Skill seeded,
  FakeSkillRepository repository,
);

Future<void> checkEachSingleSkillSeeding({
  required int seed,
  required SingleSkillCheck check,
}) async {
  final Random random = seededRandom(seed);

  for (int i = 0; i < _singleSkillIterations; i += 1) {
    final Skill seeded = randomSeededSkill(random, 0);
    final FakeSkillRepository repository = buildSkillRepository(<Skill>[
      seeded,
    ]);
    await check(random, seeded, repository);
  }
}

typedef WatchedSkillRepository = ({
  FakeSkillRepository repository,
  List<String> before,
  NotificationCounter counter,
});

WatchedSkillRepository watchRandomSkillRepository(Random random) {
  final FakeSkillRepository repository = buildSkillRepository(
    randomSeededSkills(random),
  );
  final List<String> before = describeSkills(repository.listSkills());
  final NotificationCounter counter = NotificationCounter();
  repository.addListener(counter.record);
  return (repository: repository, before: before, counter: counter);
}

void expectSkillRepositoryUnchanged(WatchedSkillRepository watched) {
  expect(describeSkills(watched.repository.listSkills()), watched.before);
  expect(watched.counter.count, 0);
}
