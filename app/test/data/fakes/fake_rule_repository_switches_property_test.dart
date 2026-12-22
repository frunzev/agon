import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/library.dart';
import 'package:agent_orchestration/data/repository/record_not_found.dart';

import '../../support/random_inputs.dart';
import 'support/rule_change_checks.dart';
import 'support/rule_inputs.dart';
import 'support/seeded_rule_picks.dart';

const String _typePrefix = 'test_fake_rule_repository';

typedef _Switch = Future<Rule> Function(RuleId ruleId);

_Switch _pickSwitch(Random random, CountedRules counted) {
  if (random.nextBool()) {
    return counted.repository.turnRuleOn;
  }
  return counted.repository.turnRuleOff;
}

void main() {
  test('${_typePrefix}_turn_rule_on_property_only_the_switch_'
      'changes', () async {
    final Random random = seededRandom(66101);

    for (final SeededRulePick pick in generateSeededRulePicks(random)) {
      final Rule switched = await pick.counted.repository.turnRuleOn(
        pick.rule.id,
      );

      expect(switched.enabled, isTrue);
      expect(switched.id, pick.rule.id);
      expectOnlyTheSwitchChanged(switched: switched, picked: pick.rule);
    }
  });

  test('${_typePrefix}_turn_rule_on_property_is_idempotent', () async {
    final Random random = seededRandom(66102);

    for (final SeededRulePick pick in generateSeededRulePicks(random)) {
      final FakeRuleRepository repository = pick.counted.repository;

      final Rule once = await repository.turnRuleOn(pick.rule.id);
      final Rule twice = await repository.turnRuleOn(pick.rule.id);

      expect(describeRuleContent(twice), describeRuleContent(once));
      expect(repository.listRules().length, pick.counted.seeded.length);
    }
  });

  test('${_typePrefix}_turn_rule_on_property_unknown_ids_change_'
      'nothing', () async {
    final Random random = seededRandom(66103);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<Rule> seeded = randomSeededRules(random);
      final CountedRules counted = buildCountedRules(random, seeded);

      await expectLater(
        counted.repository.turnRuleOn(randomMissingRuleId(random)),
        throwsA(isA<RecordNotFound>()),
      );

      expectRulesUntouched(counted);
    }
  });

  test('${_typePrefix}_turn_rule_off_property_only_the_switch_'
      'changes', () async {
    final Random random = seededRandom(66104);

    for (final SeededRulePick pick in generateSeededRulePicks(random)) {
      final Rule switched = await pick.counted.repository.turnRuleOff(
        pick.rule.id,
      );

      expect(switched.enabled, isFalse);
      expectOnlyTheSwitchChanged(switched: switched, picked: pick.rule);
    }
  });

  test('${_typePrefix}_turn_rule_off_property_off_then_on_round_'
      'trips', () async {
    final Random random = seededRandom(66105);

    for (final SeededRulePick pick in generateSeededRulePicks(random)) {
      final FakeRuleRepository repository = pick.counted.repository;
      final Rule picked = pick.rule;

      await repository.turnRuleOff(picked.id);
      final Rule restored = picked.enabled
          ? await repository.turnRuleOn(picked.id)
          : repository.findRule(picked.id);

      expect(describeRuleContent(restored), describeRuleContent(picked));
    }
  });

  test('${_typePrefix}_turn_rule_off_property_unknown_ids_change_'
      'nothing', () async {
    final Random random = seededRandom(66106);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<Rule> seeded = randomSeededRules(random);
      final CountedRules counted = buildCountedRules(random, seeded);

      await expectLater(
        counted.repository.turnRuleOff(randomMissingRuleId(random)),
        throwsA(isA<RecordNotFound>()),
      );

      expectRulesUntouched(counted);
    }
  });

  test('${_typePrefix}_store_rule_property_keeps_the_place_in_the_'
      'list', () async {
    final Random random = seededRandom(66107);

    for (final CountedRules counted in generateNonEmptyCountedRules(random)) {
      final int switchCount = 1 + random.nextInt(6);

      for (int step = 0; step < switchCount; step += 1) {
        final _Switch switchRule = _pickSwitch(random, counted);
        await switchRule(pickOne(random, counted.seeded).id);
      }

      expect(listRuleIds(counted.repository), <RuleId>[
        for (final Rule rule in counted.seeded) rule.id,
      ]);
      expect(counted.notifications.count, switchCount);
    }
  });

  test('${_typePrefix}_store_rule_property_leaves_other_rules_'
      'alone', () async {
    final Random random = seededRandom(66108);

    for (final SeededRulePick pick in generateSeededRulePicks(random)) {
      final FakeRuleRepository repository = pick.counted.repository;
      final RuleId pickedId = pick.rule.id;

      await repository.updateRule(pickedId, randomRuleDraft(random));

      for (final Rule other in pick.counted.seeded) {
        if (other.id != pickedId) {
          expect(identical(repository.findRule(other.id), other), isTrue);
        }
      }
    }
  });

  test('${_typePrefix}_store_rule_property_returns_what_is_'
      'listed', () async {
    final Random random = seededRandom(66109);

    for (final SeededRulePick pick in generateSeededRulePicks(random)) {
      final CountedRules counted = pick.counted;
      final _Switch switchRule = _pickSwitch(random, counted);

      final Rule stored = await switchRule(pick.rule.id);

      expect(
        identical(counted.repository.findRule(pick.rule.id), stored),
        isTrue,
      );
      expect(counted.repository.listRules(), contains(stored));
    }
  });
}
