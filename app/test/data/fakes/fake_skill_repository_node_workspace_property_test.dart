import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/library.dart';
import 'package:agent_orchestration/data/node_backed.dart';
import 'package:agent_orchestration/data/repository/skill_repository.dart';

import '../../support/random_inputs.dart';
import '../node_backed/support/simulated_catalog_node.dart';
import 'support/operation_agreement_tests.dart';
import 'support/rule_inputs.dart';
import 'support/seeded_catalog_nodes.dart';
import 'support/simulated_skill_seeds.dart';
import 'support/skill_inputs.dart';
import 'support/twin_refusals.dart';
import 'support/twin_step_sequences.dart';
import 'support/workspace_scope_inputs.dart';

const String _typePrefix = 'test_fake_skill_repository';
const int _sequenceIterations = 40;
const int _longestSequence = 12;
const int _largestSeededCount = 5;
const SkillId _missingSkillId = SkillId('skill-missing');

enum _Focus {
  listSkills('list_skills'),
  findSkill('find_skill'),
  createSkill('create_skill'),
  updateSkill('update_skill'),
  deleteSkill('delete_skill');

  _Focus(this.methodName);

  final String methodName;
}

enum _SkillEdit { createSkill, updateSkill, deleteSkill }

typedef _Pair = ({
  FakeSkillRepository fake,
  NodeBackedSkillRepository nodeBacked,
  FakeWorkspaceRepository workspaces,
  List<WorkspaceId> workspaceIds,
});

typedef _Step = ({
  WorkspaceId? target,
  _SkillEdit edit,
  int at,
  SkillDraft draft,
});

Future<_Pair> _buildPair(Random random) async {
  final CatalogOverRandomWorkspaces catalog = openCatalogOverRandomWorkspaces(
    random,
  );
  final List<WorkspaceId> workspaceIds = catalog.workspaceIds;
  final SimulatedCatalogNode simulated = catalog.simulated;
  final List<Skill> modelSkills = seedSimulatedSkills(
    random: random,
    simulated: simulated,
    workspaceIds: workspaceIds,
    count: random.nextInt(_largestSeededCount + 1),
    nameSkill: (Random random, int index) => 'seeded-${random.nextInt(4)}',
    pickScope: (Random random) => randomScopeOver(random, workspaceIds),
  );
  final NodeBackedSkillRepository nodeBacked = NodeBackedSkillRepository(
    channel: simulated.channel,
    workspaceRepository: catalog.workspaces,
  );
  await nodeBacked.load();
  return (
    fake: buildSkillRepositoryIn(modelSkills, catalog.workspaces),
    nodeBacked: nodeBacked,
    workspaces: catalog.workspaces,
    workspaceIds: workspaceIds,
  );
}

_SkillEdit _pickEdit(Random random, _Focus focus) {
  return switch (focus) {
    _Focus.createSkill => _SkillEdit.createSkill,
    _Focus.updateSkill => _SkillEdit.updateSkill,
    _Focus.deleteSkill => _SkillEdit.deleteSkill,
    _Focus.listSkills ||
    _Focus.findSkill => pickOne(random, _SkillEdit.values),
  };
}

_Step _planStep(Random random, _Pair pair, _Focus focus) {
  final int roll = random.nextInt(4);
  final bool isSwitch = roll == 0 || (focus == _Focus.listSkills && roll > 1);
  final SkillDraft named = randomSkillDraftNamed(
    random,
    pickOne(random, <String>[
      'seeded-${random.nextInt(4)}',
      randomValidSkillName(random),
      randomInvalidSkillName(random),
    ]),
  );
  return (
    target: isSwitch ? pickOne(random, pair.workspaceIds) : null,
    edit: roll == 1 ? _SkillEdit.createSkill : _pickEdit(random, focus),
    at: random.nextInt(pair.nodeBacked.listSkills().length + 1),
    draft: SkillDraft(
      name: named.name,
      summary: named.summary,
      instructions: named.instructions,
      scope: randomScopeOver(random, pair.workspaceIds),
      usage: named.usage,
      improvement: named.improvement,
    ),
  );
}

SkillId _pickSkillId(SkillRepository repository, int at) {
  final List<Skill> listed = repository.listSkills();
  if (at >= listed.length) {
    return _missingSkillId;
  }
  return listed[at].id;
}

Future<Object?> _applyEdit(SkillRepository repository, _Step step) {
  final SkillId skillId = _pickSkillId(repository, step.at);
  return switch (step.edit) {
    _SkillEdit.createSkill => repository.createSkill(step.draft),
    _SkillEdit.updateSkill => repository.updateSkill(skillId, step.draft),
    _SkillEdit.deleteSkill => repository.deleteSkill(skillId),
  };
}

Future<void> _applyStep(_Pair pair, _Step step) async {
  final WorkspaceId? target = step.target;
  if (target != null) {
    await pair.workspaces.switchWorkspace(target);
    return;
  }
  await expectBothRefuseAlike<SkillRepository>(
    apply: (SkillRepository target) => _applyEdit(target, step),
    fake: pair.fake,
    nodeBacked: pair.nodeBacked,
    isRefusal: refusesAsInvalidOrMissing,
    reason: '${step.edit}',
  );
}

String _describeContent(Skill skill) {
  return '${skill.name} ${skill.summary} ${skill.instructions} '
      '${skill.usage.name} ${skill.improvement.name} '
      '${describeScope(skill.scope)}';
}

void _expectSameFoundSkills(_Pair pair) {
  final List<Skill> fakeListing = pair.fake.listSkills();
  final List<Skill> nodeListing = pair.nodeBacked.listSkills();
  for (int index = 0; index < nodeListing.length; index += 1) {
    final Skill foundInFake = pair.fake.findSkill(fakeListing[index].id);
    final Skill foundInNode = pair.nodeBacked.findSkill(nodeListing[index].id);
    expect(_describeContent(foundInFake), _describeContent(foundInNode));
  }
}

List<String> _describeListing(SkillRepository repository) {
  return <String>[
    for (final Skill skill in repository.listSkills()) _describeContent(skill),
  ];
}

Future<_Pair> _buildAgreeingPair(Random random) async {
  final _Pair pair = await _buildPair(random);
  expect(_describeListing(pair.fake), _describeListing(pair.nodeBacked));
  return pair;
}

Future<void> _runFocusedStep(Random random, _Pair pair, _Focus focus) async {
  await _applyStep(pair, _planStep(random, pair, focus));

  await pair.nodeBacked.load();
  expect(
    _describeListing(pair.fake),
    orderedEquals(_describeListing(pair.nodeBacked)),
  );
  _expectSameFoundSkills(pair);
}

const TwinSequences<_Pair> _sequences = TwinSequences<_Pair>(
  sequenceCount: _sequenceIterations,
  longestSequence: _longestSequence,
  buildPair: _buildAgreeingPair,
);

void main() {
  testEachFocusAgreesAcrossWorkspaces<
    FakeSkillRepository,
    NodeBackedSkillRepository,
    _Focus
  >(
    typePrefix: _typePrefix,
    focuses: _Focus.values,
    firstSeed: 92301,
    methodNameOf: (_Focus focus) => focus.methodName,
    sequences: _sequences,
    runStep: _runFocusedStep,
  );
}
