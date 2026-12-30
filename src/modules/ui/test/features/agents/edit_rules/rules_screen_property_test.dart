import 'dart:math';

import 'package:agent_orchestration/features/agents/edit_rules/rule_switch.dart';
import 'package:agent_orchestration/features/agents/edit_rules/rule_text.dart';
import 'package:agent_orchestration/features/agents/edit_rules/rules_screen.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/library.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_row_data.dart';
import 'package:agent_orchestration/shared/widgets/lists/responsive_list.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/fakes.dart';
import '../../../support/random_inputs.dart';
import '../../../support/rules/everywhere_scope.dart';
import '../../../support/screens/kept_scoped_library_wiring.dart';
import 'rules_screen_page.dart';

const String _emptyTitle = 'No rules yet';

List<String> _readRuleStatuses(WidgetTester tester) {
  return <String>[
    for (final ListRowData row in _readRuleRows(tester))
      describeRuleStatus((row.end! as RuleSwitch).rule),
  ];
}

List<ListRowData> _readRuleRows(WidgetTester tester) {
  return <ListRowData>[
    for (final ResponsiveList list in tester.widgetList<ResponsiveList>(
      find.byType(ResponsiveList),
    ))
      ...list.rows,
  ];
}

List<String> _listRuleStatuses(AppDependencies dependencies) {
  return <String>[
    for (final Rule rule in listShownRules(dependencies))
      describeRuleStatus(rule),
  ];
}

void main() {
  test('test_rules_screen_constructor_property_keeps_every_field', () {
    final Random random = seededRandom(107701);

    for (int i = 0; i < propertyIterations; i += 1) {
      final AppDependencies dependencies = buildRandomRulesScreenDependencies(
        random,
        hasProjects: random.nextBool(),
      );
      final AppNavigation navigation = AppNavigation(initialRoute: rulesRoute);

      final RulesScreen screen = RulesScreen(
        ruleRepository: dependencies.ruleRepository,
        workspaceRepository: dependencies.workspaceRepository,
        projectRepository: dependencies.projectRepository,
        navigation: navigation,
      );

      expect(screen.ruleRepository, same(dependencies.ruleRepository));
      expectScopedLibraryWiringKept(
        screen,
        dependencies: dependencies,
        navigation: navigation,
      );
    }
  });

  testWidgets('test_rules_screen_constructor_property_shows_the_given_'
      'rules_by_name', (WidgetTester tester) async {
    final Random random = seededRandom(107702);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final bool hasProjects = random.nextBool();
      final List<Rule> rules = randomListedRules(
        random,
        knownProjectIds: listKnownProjectIds(hasProjects: hasProjects),
      )..shuffle(random);
      final RulesScreenPage page = await pumpRulesScreen(
        tester,
        random,
        dependencies: buildRulesScreenDependencies(
          rules: rules,
          hasProjects: hasProjects,
        ),
      );

      final List<LocalKey?> keys = <LocalKey?>[
        for (final ListRowData row in _readRuleRows(tester)) row.key,
      ];
      expect(keys, <LocalKey>[
        for (final Rule rule in listShownRules(page.dependencies))
          ValueKey<RuleId>(rule.id),
      ]);
      expect(keys, hasLength(rules.length));
    }
  });

  testWidgets('test_rules_screen_build_property_follows_switches_made_'
      'elsewhere', (WidgetTester tester) async {
    final Random random = seededRandom(107704);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final bool hasProjects = random.nextBool();
      final RulesScreenPage page = await pumpRulesScreen(
        tester,
        random,
        dependencies: buildRulesScreenDependencies(
          rules: randomNonEmptyListedRules(random, hasProjects: hasProjects),
          hasProjects: hasProjects,
        ),
      );
      final Rule switched = pickOne(
        random,
        page.dependencies.ruleRepository.listRules(),
      );

      if (switched.enabled) {
        await page.dependencies.ruleRepository.turnRuleOff(switched.id);
      } else {
        await page.dependencies.ruleRepository.turnRuleOn(switched.id);
      }
      await tester.pump();

      expect(_readRuleStatuses(tester), _listRuleStatuses(page.dependencies));
    }
  });

  testWidgets('test_rules_screen_build_property_rows_follow_added_and_'
      'deleted_rules', (WidgetTester tester) async {
    final Random random = seededRandom(107705);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final RulesScreenPage page = await pumpRulesScreen(
        tester,
        random,
        dependencies: buildRandomRulesScreenDependencies(
          random,
          hasProjects: random.nextBool(),
        ),
      );
      final FakeRuleRepository rules =
          page.dependencies.ruleRepository as FakeRuleRepository;
      final List<Rule> listed = rules.listRules();

      if (listed.isNotEmpty && random.nextBool()) {
        await rules.deleteRule(pickOne(random, listed).id);
      } else {
        await rules.createRule(
          RuleDraft(
            title: 'Added ${randomText(random)}',
            details: randomText(random),
            scope: everywhereScope,
          ),
        );
      }
      await tester.pump();

      final int shownCount = _readRuleRows(tester).length;
      final Matcher emptyShown = rules.listRules().isEmpty
          ? findsOneWidget
          : findsNothing;
      expect(shownCount, rules.listRules().length);
      expect(find.text(_emptyTitle), emptyShown);
    }
  });

  testWidgets('test_rules_screen_build_property_renders_hostile_rules_at_'
      'any_size', (WidgetTester tester) async {
    final Random random = seededRandom(107706);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      await pumpRulesScreen(
        tester,
        random,
        dependencies: buildRandomRulesScreenDependencies(
          random,
          hasProjects: random.nextBool(),
        ),
      );

      expect(tester.takeException(), isNull);
      expect(find.text('Rules'), findsWidgets);
    }
  });
}
