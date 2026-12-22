import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/clock.dart';
import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/library.dart';
import 'package:agent_orchestration/data/node_backed.dart';
import 'package:agent_orchestration/data/repository/rule_repository.dart';
import 'package:agent_orchestration/data/repository/workspace_repository.dart';

import '../../support/random_inputs.dart';
import '../../support/sample_scopes.dart';
import '../node_backed/support/node_backed_harness.dart';
import '../node_backed/support/simulated_catalog_node.dart';
import 'support/operation_agreement_tests.dart';
import 'support/rule_inputs.dart';
import 'support/rule_twin_picks.dart';
import 'support/seeded_catalog_nodes.dart';
import 'support/twin_refusals.dart';
import 'support/twin_step_sequences.dart';

const String _typePrefix = 'test_fake_rule_repository';
const int _sequenceIterations = 40;
const int _longestSequence = 10;
const int _largestSeededCount = 4;

enum _Operation {
  createRule('create_rule'),
  updateRule('update_rule'),
  turnRuleOn('turn_rule_on'),
  turnRuleOff('turn_rule_off'),
  deleteRule('delete_rule');

  _Operation(this.methodName);

  final String methodName;
}

typedef _Pair = ({
  FakeRuleRepository fake,
  NodeBackedRuleRepository nodeBacked,
});

typedef _PlannedStep = ({_Operation operation, int at, RuleDraft draft});

List<String> _describeListing(RuleRepository repository) {
  return <String>[
    for (final Rule rule in repository.listRules()) describeRuleContent(rule),
  ];
}

void _seedRule(Random random, SimulatedCatalogNode simulated, int index) {
  final Map<String, Object?> rule = simulated.addRule(
    workspaceId: harnessWorkspaceId.value,
    title: 'Seeded rule $index',
  );
  rule['enabled'] = random.nextBool();
}

Future<_Pair> _buildPair(Random random) async {
  final SimulatedCatalogNode simulated = seedSimulatedCatalog(
    random,
    largestSeededCount: _largestSeededCount,
    seedRecord: _seedRule,
  );
  final WorkspaceRepository workspaceRepository =
      buildSingleWorkspaceRepository();
  final NodeBackedRuleRepository nodeBacked = NodeBackedRuleRepository(
    channel: simulated.channel,
    workspaceRepository: workspaceRepository,
  );
  await nodeBacked.load();
  final FakeRuleRepository fake = FakeRuleRepository(
    rules: nodeBacked.listRules(),
    clock: FixedClock(randomUtcMoment(random)),
    workspaceRepository: workspaceRepository,
  );
  return (fake: fake, nodeBacked: nodeBacked);
}

_PlannedStep _planStep(Random random, _Pair pair, _Operation focus) {
  final int listedCount = pair.nodeBacked.listRules().length;
  final _Operation operation = random.nextInt(3) == 0
      ? _Operation.createRule
      : focus;
  final RuleDraft draft = randomTwinRuleDraft(random, pickScope: randomScope);
  return (
    operation: operation,
    at: random.nextInt(listedCount + 1),
    draft: draft,
  );
}

Future<Object?> _applyStep(RuleRepository target, _PlannedStep step) {
  final RuleId ruleId = pickListedRuleId(target, step.at);
  return switch (step.operation) {
    _Operation.createRule => target.createRule(step.draft),
    _Operation.updateRule => target.updateRule(ruleId, step.draft),
    _Operation.turnRuleOn => target.turnRuleOn(ruleId),
    _Operation.turnRuleOff => target.turnRuleOff(ruleId),
    _Operation.deleteRule => target.deleteRule(ruleId),
  };
}

Future<void> _runStepOnBoth(
  Random random,
  _Pair pair,
  _Operation focus,
) async {
  final _PlannedStep planned = _planStep(random, pair, focus);

  await expectBothRefuseAlike<RuleRepository>(
    apply: (RuleRepository target) => _applyStep(target, planned),
    fake: pair.fake,
    nodeBacked: pair.nodeBacked,
    isRefusal: refusesAsInvalidOrMissing,
    reason: '$planned',
  );
  await pair.nodeBacked.load();
  expect(
    _describeListing(pair.fake),
    orderedEquals(_describeListing(pair.nodeBacked)),
  );
}

const TwinSequences<_Pair> _sequences = TwinSequences<_Pair>(
  sequenceCount: _sequenceIterations,
  longestSequence: _longestSequence,
  buildPair: _buildPair,
);

void main() {
  testEachOperationAgreesWithNodeBacked<
    FakeRuleRepository,
    NodeBackedRuleRepository,
    _Operation
  >(
    typePrefix: _typePrefix,
    operations: _Operation.values,
    firstSeed: 66301,
    methodNameOf: (_Operation operation) => operation.methodName,
    sequences: _sequences,
    runStep: _runStepOnBoth,
  );
}
