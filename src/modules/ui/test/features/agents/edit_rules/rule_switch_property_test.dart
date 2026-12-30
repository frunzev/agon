import 'dart:math';

import 'package:agent_orchestration/features/agents/edit_rules/rule_switch.dart';
import 'package:agent_orchestration/shared/data/models/library.dart';
import 'package:agent_orchestration/shared/data/repository/rule_repository.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/form_finders.dart';
import '../../../support/random_inputs.dart';
import 'rules_screen_page.dart';

void main() {
  testWidgets('test_rule_switch_property_each_press_flips_the_rule', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(107901);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final RulesScreenPage page = await pumpRulesScreen(
        tester,
        random,
        dependencies: buildRulesScreenDependencies(
          rules: randomNonEmptyListedRules(random, hasProjects: true),
          hasProjects: true,
        ),
      );
      final RuleRepository rules = page.dependencies.ruleRepository;
      final Rule switched = pickOne(random, rules.listRules());
      final Finder ruleSwitch = find.byWidgetPredicate(
        (Widget widget) =>
            widget is RuleSwitch && widget.rule.id == switched.id,
      );

      await tapVisible(tester, ruleSwitch);
      await tester.pump();

      expect(rules.findRule(switched.id).enabled, !switched.enabled);
      expect(page.navigation.currentRoute, rulesRoute);
    }
  });
}
