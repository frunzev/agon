import 'dart:math';

import 'package:agent_orchestration/shared/data/models/library.dart';
import 'package:agent_orchestration/shared/data/models/skill_change.dart';
import 'package:agent_orchestration/shared/data/repository/record_not_found.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../node_backed/support/skill_repository_rig.dart';
import 'support/contract_step_failures.dart';
import 'support/skill_change_contract_runs.dart';
import 'support/skill_contract_rigs.dart';
import 'support/skill_contract_steps.dart';

const String _typePrefix = 'test_skill_repository';

Future<List<SkillOutcome>> _update(
  Random random,
  SkillContractWorld world,
  SkillTarget target,
) {
  return updateOnEverySkillRepository(random, world, target);
}

Future<List<SkillOutcome>> _delete(
  Random random,
  SkillContractWorld world,
  SkillTarget target,
) {
  return deleteOnEverySkillRepository(world, target);
}

Future<List<SkillOutcome>> _undo(
  Random random,
  SkillContractWorld world,
  SkillTarget target,
) {
  return undoOnEverySkillRepository(world, target);
}

List<String> _describeHistoryModel(List<SkillChange> history) {
  return <String>[
    for (final SkillChange change in history)
      '${change.origin.runtimeType} ${change.savedAt}',
  ];
}

Future<void> _expectHistoryGrowsOnlyWhenInstructionsChange(
  Random random,
  SkillContractWorld world,
  SkillTarget target,
) async {
  final Skill before = world.rig.skills.findSkill(target.fixedId);
  final bool isChangingInstructions = random.nextBool();
  final String instructions = isChangingInstructions
      ? '${before.instructions} ${randomText(random)} changed'
      : before.instructions;
  final SkillDraft draft = SkillDraft(
    name: before.name,
    summary: randomText(random),
    instructions: instructions,
    scope: before.scope,
    usage: pickOne(random, SkillUsage.values),
    improvement: pickOne(random, SkillImprovement.values),
  );

  final List<SkillOutcome> outcomes =
      await updateWithDraftOnEverySkillRepository(world, target, draft);

  expectSkillOutcomesAgree(outcomes);
  expect(isSkillRefused(outcomes), isFalse);
  final Skill after = world.rig.skills.findSkill(target.fixedId);
  final List<String> expectedHistory = <String>[
    ..._describeHistoryModel(before.history),
    if (isChangingInstructions)
      ..._describeHistoryModel(<SkillChange>[after.history.last]),
  ];
  final int excess = max(0, expectedHistory.length - rustKeptSkillChanges);
  expect(
    _describeHistoryModel(after.history),
    expectedHistory.sublist(excess),
  );
  expect(after.instructions, instructions);
  expect(after.source, before.source);
  if (isChangingInstructions) {
    expect(after.history.last.origin, isA<PersonEdit>());
  }
}

Future<void> _expectDeleteRemovesExactlyTheDeletedSkill(
  Random random,
  SkillContractWorld world,
  SkillTarget target,
) async {
  final Skill doomed = world.rig.skills.findSkill(target.fixedId);
  final List<String> expected = describeListedSkills(world.rig.skills);
  expected.remove(describeSkillContent(doomed));

  final List<SkillOutcome> outcomes = await deleteOnEverySkillRepository(
    world,
    target,
  );

  expectSkillOutcomesAgree(outcomes);
  expect(isSkillRefused(outcomes), isFalse);
  for (final NamedSkillRepository implementation in world.implementations) {
    expect(describeListedSkills(implementation.repository), expected);
    expect(
      findListedSkillNamed(implementation.repository, doomed.name),
      isNull,
    );
  }
  final Object? failure = await findStepFailure(
    () async => world.rig.skills.findSkill(doomed.id),
  );
  expect(failure, isA<RecordNotFound>());
}

Future<void> _expectUndoWalksBackAgentChangesOnly(
  Random random,
  SkillContractWorld world,
  SkillTarget target,
) async {
  final int undoCount = 1 + random.nextInt(longestSkillStepSequence);

  for (int undo = 0; undo < undoCount; undo += 1) {
    final Skill before = world.rig.skills.findSkill(target.fixedId);
    final bool isUndoable =
        before.history.isNotEmpty &&
        before.history.last.origin is AgentRunOrigin;

    final List<SkillOutcome> outcomes = await undoOnEverySkillRepository(
      world,
      target,
    );

    expectSkillOutcomesAgree(outcomes);
    expectSkillListingsAgree(world);
    expect(isSkillRefused(outcomes), !isUndoable);
    final Skill after = world.rig.skills.findSkill(target.fixedId);
    if (!isUndoable) {
      expect(describeSkillContent(after), describeSkillContent(before));
      continue;
    }
    expect(
      _describeHistoryModel(after.history),
      _describeHistoryModel(before.history)
          .sublist(0, before.history.length - 1),
    );
  }
}

void main() {
  test('${_typePrefix}_update_skill_property_every_implementation_agrees_'
      'on_the_outcome', () async {
    await expectAgreementOnRandomSkillTargets(86201, _update);
  });

  test('${_typePrefix}_update_skill_property_history_grows_only_when_'
      'instructions_change', () async {
    await checkListedSkillTargetsAfterRandomSteps(
      86202,
      _expectHistoryGrowsOnlyWhenInstructionsChange,
    );
  });

  test('${_typePrefix}_update_skill_property_refused_targets_change_'
      'nothing', () async {
    await expectRefusedSkillTargetsChangeNothing(86203, _update);
  });

  test('${_typePrefix}_delete_skill_property_every_implementation_agrees_'
      'on_the_outcome', () async {
    await expectAgreementOnRandomSkillTargets(86204, _delete);
  });

  test('${_typePrefix}_delete_skill_property_removes_exactly_the_deleted_'
      'skill', () async {
    await checkListedSkillTargetsAfterRandomSteps(
      86205,
      _expectDeleteRemovesExactlyTheDeletedSkill,
    );
  });

  test('${_typePrefix}_delete_skill_property_refused_targets_change_'
      'nothing', () async {
    await expectRefusedSkillTargetsChangeNothing(86206, _delete);
  });

  test('${_typePrefix}_undo_latest_agent_change_property_every_'
      'implementation_agrees_on_the_outcome', () async {
    await expectAgreementOnRandomSkillTargets(86207, _undo);
  });

  test('${_typePrefix}_undo_latest_agent_change_property_walks_back_agent_'
      'changes_only', () async {
    await checkListedSkillTargetsAfterRandomSteps(
      86208,
      _expectUndoWalksBackAgentChangesOnly,
    );
  });

  test('${_typePrefix}_undo_latest_agent_change_property_refused_targets_'
      'change_nothing', () async {
    await expectRefusedSkillTargetsChangeNothing(86209, _undo);
  });
}
