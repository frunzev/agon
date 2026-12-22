import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/clock.dart';
import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/library.dart';
import 'package:agent_orchestration/data/node_backed.dart';
import 'package:agent_orchestration/data/repository/rule_repository.dart';

import '../../support/random_inputs.dart';
import '../node_backed/support/simulated_catalog_node.dart';
import 'support/operation_agreement_tests.dart';
import 'support/rule_inputs.dart';
import 'support/rule_twin_picks.dart';
import 'support/seeded_catalog_nodes.dart';
import 'support/simulated_scoped_rules.dart';
import 'support/twin_refusals.dart';
import 'support/twin_step_sequences.dart';
import 'support/workspace_scope_inputs.dart';

const String _typePrefix = 'test_fake_rule_repository';
const int _sequenceIterations = 40;
const int _longestSequence = 12;
const int _largestSeededCount = 5;

enum _Focus {
  listRules('list_rules'),
  findRule('find_rule'),
  createRule('create_rule'),
  updateRule('update_rule'),
  deleteRule('delete_rule');

  _Focus(this.methodName);

  final String methodName;
}

enum _RuleEdit { createRule, updateRule, deleteRule }

sealed class _Step {
  const _Step();
}

final class _SwitchStep extends _Step {
  const _SwitchStep(this.target);

  final WorkspaceId target;
}

final class _EditStep extends _Step {
  const _EditStep({required this.edit, required this.at, required this.draft});

  final _RuleEdit edit;
  final int at;
  final RuleDraft draft;
}

typedef _Pair = ({
  FakeRuleRepository fake,
  NodeBackedRuleRepository nodeBacked,
  FakeWorkspaceRepository workspaces,
  List<WorkspaceId> workspaceIds,
});

Future<_Pair> _buildPair(Random random) async {
  final CatalogOverRandomWorkspaces catalog = openCatalogOverRandomWorkspaces(
    random,
  );
  final List<WorkspaceId> workspaceIds = catalog.workspaceIds;
  final SimulatedCatalogNode simulated = catalog.simulated;
  final List<Rule> modelRules = seedSimulatedRules(
    random: random,
    simulated: simulated,
    workspaceIds: workspaceIds,
    count: random.nextInt(_largestSeededCount + 1),
  );
  final NodeBackedRuleRepository nodeBacked = NodeBackedRuleRepository(
    channel: simulated.channel,
    workspaceRepository: catalog.workspaces,
  );
  await nodeBacked.load();
  final FakeRuleRepository fake = FakeRuleRepository(
    rules: modelRules,
    clock: FixedClock(randomUtcMoment(random)),
    workspaceRepository: catalog.workspaces,
  );
  return (
    fake: fake,
    nodeBacked: nodeBacked,
    workspaces: catalog.workspaces,
    workspaceIds: workspaceIds,
  );
}

_RuleEdit _pickFocusedEdit(Random random, _Focus focus) {
  return switch (focus) {
    _Focus.createRule => _RuleEdit.createRule,
    _Focus.updateRule => _RuleEdit.updateRule,
    _Focus.deleteRule => _RuleEdit.deleteRule,
    _Focus.listRules || _Focus.findRule => pickOne(random, _RuleEdit.values),
  };
}

_Step _planStep(Random random, _Pair pair, _Focus focus) {
  final int roll = random.nextInt(4);
  final bool isSwitch = roll == 0 || (focus == _Focus.listRules && roll > 1);
  if (isSwitch) {
    return _SwitchStep(pickOne(random, pair.workspaceIds));
  }

  final _RuleEdit edit = roll == 1
      ? _RuleEdit.createRule
      : _pickFocusedEdit(random, focus);
  final RuleDraft draft = randomTwinRuleDraft(
    random,
    pickScope: (Random random) => randomScopeOver(random, pair.workspaceIds),
  );
  final int listedCount = pair.nodeBacked.listRules().length;
  return _EditStep(
    edit: edit,
    at: random.nextInt(listedCount + 1),
    draft: draft,
  );
}

Future<Object?> _applyEdit(RuleRepository repository, _EditStep step) {
  final RuleId ruleId = pickListedRuleId(repository, step.at);
  return switch (step.edit) {
    _RuleEdit.createRule => repository.createRule(step.draft),
    _RuleEdit.updateRule => repository.updateRule(ruleId, step.draft),
    _RuleEdit.deleteRule => repository.deleteRule(ruleId),
  };
}

Future<void> _applyStep(_Pair pair, _Step step) async {
  switch (step) {
    case _SwitchStep():
      await pair.workspaces.switchWorkspace(step.target);
    case _EditStep():
      await expectBothRefuseAlike<RuleRepository>(
        apply: (RuleRepository target) => _applyEdit(target, step),
        fake: pair.fake,
        nodeBacked: pair.nodeBacked,
        isRefusal: refusesAsInvalidOrMissing,
        reason: '${step.edit}',
      );
  }
}

void _expectSameFoundRules(_Pair pair) {
  final List<Rule> fakeListing = pair.fake.listRules();
  final List<Rule> nodeListing = pair.nodeBacked.listRules();
  for (int index = 0; index < nodeListing.length; index += 1) {
    final Rule foundInFake = pair.fake.findRule(fakeListing[index].id);
    final Rule foundInNode = pair.nodeBacked.findRule(nodeListing[index].id);
    expect(describeRuleContent(foundInFake), describeRuleContent(foundInNode));
  }
}

Future<_Pair> _buildAgreeingPair(Random random) async {
  final _Pair pair = await _buildPair(random);
  expect(
    describeRuleListing(pair.fake),
    orderedEquals(describeRuleListing(pair.nodeBacked)),
  );
  return pair;
}

Future<void> _runFocusedStep(Random random, _Pair pair, _Focus focus) async {
  await _applyStep(pair, _planStep(random, pair, focus));

  await pair.nodeBacked.load();
  expect(
    describeRuleListing(pair.fake),
    orderedEquals(describeRuleListing(pair.nodeBacked)),
  );
  _expectSameFoundRules(pair);
}

const TwinSequences<_Pair> _sequences = TwinSequences<_Pair>(
  sequenceCount: _sequenceIterations,
  longestSequence: _longestSequence,
  buildPair: _buildAgreeingPair,
);

void main() {
  testEachFocusAgreesAcrossWorkspaces<
    FakeRuleRepository,
    NodeBackedRuleRepository,
    _Focus
  >(
    typePrefix: _typePrefix,
    focuses: _Focus.values,
    firstSeed: 76101,
    methodNameOf: (_Focus focus) => focus.methodName,
    sequences: _sequences,
    runStep: _runFocusedStep,
  );
}
