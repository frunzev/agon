import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/library.dart';
import 'package:agent_orchestration/data/models/scope.dart';
import 'package:agent_orchestration/data/repository/record_not_found.dart';

import '../../support/people_facing_refusal_matchers.dart';
import '../../support/random_inputs.dart';
import 'support/home_libraries.dart';
import 'support/opened_node_library.dart';
import 'support/simulated_catalog_node.dart';

void main() {
  test('test_turn_rule_on_property_matches_node_state', () async {
    final Random random = seededRandom(9804);
    final HomeLibrary home = await openHomeLibrary();
    final OpenedLibrary opened = home.opened;
    for (int i = 0; i < 4; i += 1) {
      await opened.rules.createRule(
        RuleDraft(
          title: 'Rule $i',
          details: 'Details',
          scope: const Scope.everywhere(),
        ),
      );
    }

    for (int i = 0; i < propertyIterations; i += 1) {
      final Rule rule = pickOne(random, opened.rules.listRules());
      final Rule switched = random.nextBool()
          ? await opened.rules.turnRuleOn(rule.id)
          : await opened.rules.turnRuleOff(rule.id);
      expect(switched.id, rule.id);
      for (final Map<String, Object?> stored in home.simulated.rules) {
        final Rule local = opened.rules.listRules().firstWhere(
          (Rule candidate) => candidate.id.value == stored['id'],
        );
        expect(local.enabled, stored['enabled']);
      }
    }
    await expectLater(
      opened.rules.turnRuleOn(const RuleId('missing')),
      throwsA(isA<RecordNotFound>()),
    );
    expect(
      opened.rules.listRules().length,
      listNodeIds(home.simulated.rules, home.workspaceId).length,
    );
    closeLibrary(opened);
  });

  test('test_create_rule_property_rejects_empty_titles', () async {
    final Random random = seededRandom(9805);
    final SimulatedCatalogNode simulated = SimulatedCatalogNode(
      hasAccount: true,
    );
    simulated.addWorkspace('home');
    final OpenedLibrary opened = await openLibrary(simulated);

    for (int i = 0; i < propertyIterations; i += 1) {
      final String title = pickOne(random, <String>['', '  ', 'Keep it $i']);
      final Future<Rule> creating = opened.rules.createRule(
        RuleDraft(
          title: title,
          details: randomText(random),
          scope: const Scope.everywhere(),
        ),
      );
      if (title.trim().isEmpty) {
        await expectLater(creating, throwsPeopleFacingRefusal);
        continue;
      }
      final Rule rule = await creating;
      expect(rule.title, title.trim());
      expect(rule.enabled, isTrue);
    }
    expect(opened.rules.listRules().length, simulated.rules.length);
    closeLibrary(opened);
  });

  test('test_create_skill_property_node_failure_changes_nothing', () async {
    final Random random = seededRandom(9806);
    final SimulatedCatalogNode simulated = SimulatedCatalogNode(
      hasAccount: true,
    );
    simulated.addWorkspace('home');
    final OpenedLibrary opened = await openLibrary(simulated);
    simulated.failingCommands.addAll(<String>['create_skill', 'create_rule']);

    for (int i = 0; i < propertyIterations; i += 1) {
      await expectLater(
        opened.skills.createSkill(buildSkillDraft('skill-$i')),
        throwsStateError,
      );
      await expectLater(
        opened.rules.createRule(
          RuleDraft(
            title: 'Rule $i',
            details: randomText(random),
            scope: const Scope.everywhere(),
          ),
        ),
        throwsStateError,
      );
      expect(opened.skills.listSkills(), isEmpty);
      expect(opened.rules.listRules(), isEmpty);
    }
    closeLibrary(opened);
  });
}
