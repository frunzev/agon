import 'dart:math';

import 'package:agent_orchestration/shared/data/models/library.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/gallery/gallery_library.dart';
import '../support/random_inputs.dart';
import '../support/screens/random_page_windows.dart';
import 'bound_features.dart';
import 'gherkin/feature_model.dart' hide Rule;
import 'gherkin/scenario_running.dart';
import 'main_agent_ui_world.dart';
import 'rules_ui_steps.dart';
import 'ui_scenarios.dart';

const int _mostSwitches = 6;

void main() {
  for (final Scenario scenario in selectUiScenarios(rulesFeatureFile)) {
    testWidgets(scenario.name, (WidgetTester tester) async {
      await runScenario<MainAgentUiWorld>(
        scenario: scenario,
        steps: rulesSteps,
        world: MainAgentUiWorld(tester: tester),
      );
    });
  }

  testWidgets('test_switch_rule_property_changes_only_the_switched_rule', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1827401);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final MainAgentUiWorld world = MainAgentUiWorld(tester: tester);
      final Map<String, bool> expectedRules = <String, bool>{
        for (final Rule rule in galleryRules) rule.title: rule.enabled,
      };
      await world.openApp(const SectionRoute(AppSection.rules));

      final int switchCount = 1 + random.nextInt(_mostSwitches);
      for (int count = 0; count < switchCount; count += 1) {
        final String title = pickOne(random, galleryRules).title;
        await switchRule(world, title);
        expectedRules[title] = !expectedRules[title]!;
      }

      for (final MapEntry<String, bool> rule in expectedRules.entries) {
        expect(isRuleOn(world, rule.key), rule.value, reason: rule.key);
      }
    }
  });

  testWidgets('test_rules_screen_property_fills_a_window_of_any_size', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1827402);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final MainAgentUiWorld world = MainAgentUiWorld(tester: tester);
      world.windowSize = randomPageWindowSize(random);

      await world.openApp(const SectionRoute(AppSection.rules));
      expectRulesFillPage(world);

      await openProjectRules(world, 'project-${random.nextInt(1000)}');
      expectRulesFillPage(world);
    }
  });
}
