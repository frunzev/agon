import 'dart:math';

import 'package:agent_orchestration/features/agents/edit_rules/project_rules.dart';
import 'package:agent_orchestration/shared/data/models/library.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_group.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/form_finders.dart';
import '../../../support/random_inputs.dart';
import '../../../support/sample_scopes.dart';
import '../../../support/screens/back_link_steps.dart';
import 'project_rules_inputs.dart';

Finder _findSwitch(Rule rule, Project project) {
  return find.bySemanticsLabel('Use "${rule.title}" in ${project.name}');
}

void main() {
  testWidgets('test_project_rules_screen_build_page_property_shows_the_'
      'used_rules_until_asked', (WidgetTester tester) async {
    final Random random = seededRandom(1050904);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ShownProjectRules shown = await pumpRandomProjectRules(
        tester,
        random,
      );

      expect(tester.takeException(), isNull);
      final List<Rule> rules = shown.dependencies.ruleRepository.listRules();
      for (final Rule rule in rules) {
        final bool isUsed = shown.applying.contains(rule) && rule.enabled;
        expect(find.text(rule.title), isUsed ? findsOneWidget : findsNothing);
      }

      await showUnusedRules(tester, shown.applying);
      for (final Rule rule in rules) {
        expect(
          find.text(rule.title),
          shown.applying.contains(rule) ? findsOneWidget : findsNothing,
        );
      }
      expect(
        find.text('No rules yet'),
        shown.applying.isEmpty ? findsOneWidget : findsNothing,
      );
    }
  });

  testWidgets('test_project_rules_screen_build_groups_property_every_rule_'
      'stands_in_its_group', (WidgetTester tester) async {
    final Random random = seededRandom(1050906);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ShownProjectRules shown = await pumpRandomProjectRules(
        tester,
        random,
      );
      await showUnusedRules(tester, shown.applying);
      int groupedCount = 0;
      for (final ListGroup group in tester.widgetList<ListGroup>(
        find.byType(ListGroup),
      )) {
        groupedCount += group.count;
      }

      expect(groupedCount, shown.applying.length);
      for (final Rule rule in shown.applying) {
        final RuleReach reach = findRuleReach(rule, galleryCatalog);
        final String label = switch (reach) {
          RuleReach.oneProject => 'Only ${shown.project.name}',
          RuleReach.severalProjects => 'Shared with other projects',
          RuleReach.allProjects => 'From all projects',
        };
        final ListGroup group = tester.widget(
          find.ancestor(
            of: find.text(rule.title),
            matching: find.byType(ListGroup),
          ),
        );
        expect(group.label, label);
      }
    }
  });

  testWidgets('test_rule_switch_property_only_own_rules_switch_and_do_so', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1050907);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ShownProjectRules shown = await pumpRandomProjectRules(
        tester,
        random,
      );
      await showUnusedRules(tester, shown.applying);
      for (final Rule rule in shown.applying) {
        final Finder ruleSwitch = _findSwitch(rule, shown.project);
        if (findRuleReach(rule, galleryCatalog) != RuleReach.oneProject) {
          expect(ruleSwitch, findsNothing);
          continue;
        }

        await tapVisible(tester, ruleSwitch);
        await pumpFrames(tester);

        final Rule switched = shown.dependencies.ruleRepository.findRule(
          rule.id,
        );
        expect(switched.enabled, !rule.enabled);
      }
    }
  });

  testWidgets('test_project_rules_screen_build_row_property_a_tap_opens_the_'
      'rule', (WidgetTester tester) async {
    final Random random = seededRandom(1050908);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ShownProjectRules shown = await pumpRandomProjectRules(
        tester,
        random,
      );
      if (shown.applying.isEmpty) {
        continue;
      }
      final Rule tapped = pickOne(random, shown.applying);
      await showUnusedRules(tester, shown.applying);

      await tapVisible(tester, find.text(tapped.title));
      await pumpFrames(tester);

      expect(
        shown.navigation.currentRoute,
        RuleDetailRoute.ofProject(tapped.id, shown.project.id),
      );
    }
  });

  testWidgets('test_project_rules_screen_build_page_property_goes_back_to_'
      'the_project', (WidgetTester tester) async {
    final Random random = seededRandom(1050909);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ShownProjectRules shown = await pumpRandomProjectRules(
        tester,
        random,
      );

      await tapBackLink(tester);

      expect(shown.navigation.routes, <AppRoute>[
        ProjectRoute(shown.project.id),
      ]);
    }
  });
}
