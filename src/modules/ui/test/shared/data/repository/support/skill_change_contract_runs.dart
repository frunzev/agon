import 'dart:math';

import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/library.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../../support/random_inputs.dart';
import '../../node_backed/support/skill_repository_rig.dart';
import 'skill_contract_rigs.dart';
import 'skill_contract_steps.dart';

const int _sequenceIterations = 10;
const int longestSkillStepSequence = 8;

typedef SkillTargetAction = Future<List<SkillOutcome>> Function(
  Random random,
  SkillContractWorld world,
  SkillTarget target,
);

typedef SkillTargetCheck = Future<void> Function(
  Random random,
  SkillContractWorld world,
  SkillTarget target,
);

Future<SkillContractWorld> _openSkillWorldAfterRandomSteps(
  Random random,
) async {
  final SkillContractWorld world = await openSkillContractWorld(random);
  await performRandomSkillSteps(
    random,
    world,
    stepCount: random.nextInt(longestSkillStepSequence),
  );
  return world;
}

Future<void> expectAgreementOnRandomSkillTargets(
  int seed,
  SkillTargetAction action,
) async {
  final Random random = seededRandom(seed);
  for (int i = 0; i < _sequenceIterations; i += 1) {
    final SkillContractWorld world = await openSkillContractWorld(random);
    final int stepCount = 1 + random.nextInt(longestSkillStepSequence);

    for (int step = 0; step < stepCount; step += 1) {
      final SkillTarget target = pickSkillTarget(random, world);
      expectSkillOutcomesAgree(await action(random, world, target));
      expectSkillListingsAgree(world);
    }
    closeSkillContractWorld(world);
  }
}

SkillTarget _refusedTarget(Random random, SkillContractWorld world) {
  final List<SkillId> unlisted = listUnlistedSeededSkillIds(world);
  if (unlisted.isEmpty || random.nextBool()) {
    return missingSkillTarget(random);
  }
  return (listedName: null, fixedId: pickOne(random, unlisted));
}

Future<void> expectRefusedSkillTargetsChangeNothing(
  int seed,
  SkillTargetAction action,
) async {
  final Random random = seededRandom(seed);
  for (int i = 0; i < _sequenceIterations; i += 1) {
    final SkillContractWorld world = await _openSkillWorldAfterRandomSteps(
      random,
    );
    final List<String> listingBefore = describeListedSkills(world.rig.skills);
    final List<Skill> nodeSkillsBefore = readNodeSkills(world.rig);

    final List<SkillOutcome> outcomes = await action(
      random,
      world,
      _refusedTarget(random, world),
    );

    expectSkillOutcomesAgree(outcomes);
    expect(isSkillRefused(outcomes), isTrue);
    expectSkillListingsAgree(world);
    expect(describeListedSkills(world.rig.skills), listingBefore);
    expect(
      <String>[
        for (final Skill skill in readNodeSkills(world.rig)) skill.id.value,
      ],
      <String>[for (final Skill skill in nodeSkillsBefore) skill.id.value],
    );
    closeSkillContractWorld(world);
  }
}

SkillTarget? _pickListedTarget(Random random, SkillContractWorld world) {
  final List<Skill> listed = world.rig.skills.listSkills();
  if (listed.isEmpty) {
    return null;
  }
  final Skill chosen = pickOne(random, listed);
  return (listedName: chosen.name, fixedId: chosen.id);
}

Future<void> checkListedSkillTargetsAfterRandomSteps(
  int seed,
  SkillTargetCheck check,
) async {
  final Random random = seededRandom(seed);
  for (int i = 0; i < _sequenceIterations; i += 1) {
    final SkillContractWorld world = await _openSkillWorldAfterRandomSteps(
      random,
    );
    final SkillTarget? target = _pickListedTarget(random, world);
    if (target != null) {
      await check(random, world, target);
    }
    closeSkillContractWorld(world);
  }
}
