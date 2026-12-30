import 'dart:math';

import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/library.dart';
import 'package:agent_orchestration/shared/data/models/scope.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/widgets/label_chip.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/form_finders.dart';
import '../../../support/random_inputs.dart';
import '../../../support/sample_scopes.dart';
import 'rules_screen_page.dart';

List<String> _modelScopeChips(Scope scope) {
  final WorkspaceScope workspaces = scope.workspaces;
  final ProjectScope projects = scope.projects;
  final bool hasNoWorkspace =
      workspaces is OnlyWorkspaces && workspaces.workspaces.isEmpty;
  final bool hasNoProject =
      projects is OnlyProjects && projects.projects.isEmpty;
  if (hasNoWorkspace || hasNoProject) {
    return const <String>['Nowhere'];
  }

  if (projects is OnlyProjects) {
    return <String>[
      for (final ProjectId projectId in projects.projects)
        galleryCatalog.nameOfProject(projectId),
    ];
  }
  if (workspaces is OnlyWorkspaces) {
    return <String>[
      for (final WorkspaceId workspaceId in workspaces.workspaces)
        galleryCatalog.nameOfWorkspace(workspaceId),
    ];
  }
  return const <String>[];
}

List<List<String>> _readRowChips(WidgetTester tester) {
  return <List<String>>[
    for (final ChipList chips in tester.widgetList<ChipList>(
      find.byType(ChipList),
    ))
      chips.labels,
  ];
}

Future<RulesScreenPage> _pumpListedRules(WidgetTester tester, Random random) {
  return pumpRulesScreen(
    tester,
    random,
    dependencies: buildRulesScreenDependencies(
      rules: randomNonEmptyListedRules(random, hasProjects: true),
      hasProjects: true,
    ),
  );
}

void main() {
  testWidgets('test_rules_screen_build_row_property_shows_title_details_'
      'and_scope', (WidgetTester tester) async {
    final Random random = seededRandom(107804);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final RulesScreenPage page = await _pumpListedRules(tester, random);

      final List<Rule> rules = listShownRules(page.dependencies);
      for (final Rule rule in rules) {
        expect(find.text(rule.title), findsOneWidget);
        expect(find.text(rule.details), findsWidgets);
      }
      expect(_readRowChips(tester), <List<String>>[
        for (final Rule rule in rules)
          if (_modelScopeChips(rule.scope) case final List<String> chips
              when chips.isNotEmpty)
            chips,
      ]);
    }
  });

  testWidgets('test_rules_screen_build_row_property_a_tap_opens_that_'
      'rule', (WidgetTester tester) async {
    final Random random = seededRandom(107805);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final RulesScreenPage page = await _pumpListedRules(tester, random);
      final Rule tapped = pickOne(
        random,
        page.dependencies.ruleRepository.listRules(),
      );

      await tapVisible(tester, find.text(tapped.title));
      await tester.pump();

      expect(page.navigation.routes, <AppRoute>[
        rulesRoute,
        RuleDetailRoute(tapped.id),
      ]);
    }
  });
}
