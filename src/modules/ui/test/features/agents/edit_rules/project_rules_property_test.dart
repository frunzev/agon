import 'dart:math';

import 'package:agent_orchestration/features/agents/edit_rules/project_rules.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/library.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/data/models/scope.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/gallery/gallery_moments.dart';
import '../../../support/gallery/gallery_workspaces.dart';
import '../../../support/random_inputs.dart';
import '../../../support/random_nowhere_scopes.dart';
import '../../../support/rules/everywhere_scope.dart';
import '../../../support/sample_scopes.dart';
import 'project_rules_inputs.dart';

const int _mostUnusedRules = 30;

void main() {
  test('test_find_project_rules_property_keeps_the_rule_order', () {
    final Random random = seededRandom(1050901);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<Rule> rules = randomRules(random);
      final Project project = pickOne(random, galleryProjects);

      expect(
        findProjectRules(rules, project),
        orderedEquals(listApplyingRules(rules, project)),
      );
    }
  });

  test('test_find_project_rules_property_rules_for_nowhere_never_apply', () {
    final Random random = seededRandom(1050902);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Rule rule = Rule(
        id: RuleId('nowhere-$i'),
        title: 'nowhere',
        details: '',
        scope: randomScopeListingNoPlace(random),
        enabled: true,
        addedAt: galleryNow,
      );

      expect(
        findProjectRules(<Rule>[rule], pickOne(random, galleryProjects)),
        isEmpty,
      );
    }
  });

  test('test_find_project_rules_property_everywhere_rules_always_apply', () {
    final Random random = seededRandom(1050909);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Rule rule = Rule(
        id: RuleId('everywhere-$i'),
        title: 'everywhere',
        details: '',
        scope: everywhereScope,
        enabled: random.nextBool(),
        addedAt: galleryNow,
      );
      final Project project = pickOne(random, galleryProjects);

      expect(findProjectRules(<Rule>[rule], project), <Rule>[rule]);
    }
  });

  test('test_find_rule_reach_property_follows_the_listed_projects', () {
    final Random random = seededRandom(1050920);

    for (int i = 0; i < propertyIterations; i += 1) {
      for (final Rule rule in randomRules(random)) {
        final ProjectScope projects = galleryCatalog
            .keepKnownPlaces(rule.scope)
            .projects;
        final RuleReach reach = findRuleReach(rule, galleryCatalog);

        expect(reach == RuleReach.allProjects, projects is AllProjects);
        if (projects is OnlyProjects) {
          final bool listsMany = projects.projects.length > 1;
          expect(reach == RuleReach.severalProjects, listsMany);
        }
      }
    }
  });

  test('test_describe_rule_counts_property_counts_every_rule_once', () {
    final Random random = seededRandom(1050921);
    final RegExp numbers = RegExp(r'\d+');

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<Rule> rules = randomRules(random);
      final String counts = describeRuleCounts(rules);
      int countedRules = 0;
      for (final RegExpMatch number in numbers.allMatches(counts)) {
        countedRules += int.parse(number.group(0)!);
      }

      expect(countedRules, rules.length);
      expect(counts.contains(' on'), rules.any((Rule rule) => rule.enabled));
      expect(counts.contains(' off'), rules.any((Rule rule) => !rule.enabled));
    }
  });

  test('test_offer_unused_rules_property_names_their_number', () {
    final Random random = seededRandom(1833901);

    for (int i = 0; i < propertyIterations; i += 1) {
      final int unusedCount = 1 + random.nextInt(_mostUnusedRules);
      final String verb = unusedCount == 1 ? 'is' : 'are';

      expect(
        offerUnusedRules(unusedCount),
        allOf(startsWith('Show $unusedCount rule'), endsWith(' $verb off')),
      );
    }
  });
}
