import 'dart:math';

import 'package:agent_orchestration/features/agents/edit_rules/rule_switch.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/ask_agon_button.dart';
import 'package:agent_orchestration/shared/data/models/library.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import 'rules_screen_page.dart';

const String _emptyTitle = 'No rules yet';
const String _emptyMessage =
    'Tell Agon what every agent must follow, like never pushing to '
    "main, and each run's AGENTS.md gets it.";
const String _listSummary =
    "Each run's AGENTS.md gets the rules for its project.";

void main() {
  testWidgets('test_rules_screen_build_page_property_no_rules_shows_the_'
      'empty_state', (WidgetTester tester) async {
    final Random random = seededRandom(107707);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      await pumpRulesScreen(
        tester,
        random,
        dependencies: buildRulesScreenDependencies(
          rules: const <Rule>[],
          hasProjects: random.nextBool(),
        ),
      );

      expect(find.text(_emptyTitle), findsOneWidget);
      expect(find.text(_emptyMessage), findsOneWidget);
      expect(find.byType(AskAgonButton), findsOneWidget);
      expect(find.text(_listSummary), findsNothing);
    }
  });

  testWidgets('test_rules_screen_build_page_property_without_projects_'
      'only_the_list_shows', (WidgetTester tester) async {
    final Random random = seededRandom(107709);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final List<Rule> rules = randomNonEmptyListedRules(
        random,
        hasProjects: false,
      );
      await pumpRulesScreen(
        tester,
        random,
        dependencies: buildRulesScreenDependencies(
          rules: rules,
          hasProjects: false,
        ),
      );

      expect(tester.takeException(), isNull);
      expect(find.text(_listSummary), findsOneWidget);
      expect(find.byType(RuleSwitch), findsNWidgets(rules.length));
    }
  });
}
