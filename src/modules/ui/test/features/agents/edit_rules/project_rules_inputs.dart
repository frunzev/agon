import 'dart:math';

import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/library.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/data/models/scope.dart';
import 'package:agent_orchestration/shared/data/rules/scope_rules.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../shared/bridge/support/hostile_texts.dart';
import '../../../support/app_harness.dart';
import '../../../support/form_finders.dart';
import '../../../support/gallery/gallery_moments.dart';
import '../../../support/gallery/gallery_workspaces.dart';
import '../../../support/list_harness.dart';
import '../../../support/random_inputs.dart';
import '../../../support/random_nowhere_scopes.dart';
import '../../projects/add_project/project_screen_inputs.dart';

const int _largestRuleCount = 6;

Rule _randomRule(Random random, {required String id, required Scope scope}) {
  return Rule(
    id: RuleId(id),
    title: '$id ${randomWordPhrase(random)}',
    details: randomHostileText(random),
    scope: scope,
    enabled: random.nextBool(),
    addedAt: galleryNow,
  );
}

List<Rule> randomRules(Random random) {
  return <Rule>[
    for (int index = 0; index < random.nextInt(_largestRuleCount); index += 1)
      _randomRule(
        random,
        id: 'rule-$index',
        scope: randomScopeOrNowhere(random),
      ),
  ];
}

List<Rule> randomOwnRules(Random random, Project project) {
  final Scope ownScope = Scope(
    workspaces: const AllWorkspaces(),
    projects: OnlyProjects(<ProjectId>[project.id]),
  );
  return <Rule>[
    for (int index = 0; index < random.nextInt(_largestRuleCount); index += 1)
      _randomRule(random, id: 'own-rule-$index', scope: ownScope),
  ];
}

List<Rule> listApplyingRules(List<Rule> rules, Project project) {
  return <Rule>[
    for (final Rule rule in rules)
      if (doesScopeApply(
        scope: rule.scope,
        workspaceId: project.workspaceId,
        projectId: project.id,
      ))
        rule,
  ];
}

Future<void> showUnusedRules(WidgetTester tester, List<Rule> applying) async {
  final int unusedCount = applying.where((Rule rule) => !rule.enabled).length;
  if (unusedCount > 0) {
    await tapVisible(tester, find.textContaining('Show $unusedCount rule'));
    await pumpFrames(tester);
  }
}

typedef ShownProjectRules = ({
  AppNavigation navigation,
  AppDependencies dependencies,
  Project project,
  List<Rule> applying,
});

Future<ShownProjectRules> pumpRandomProjectRules(
  WidgetTester tester,
  Random random,
) async {
  final Project project = pickOne(random, galleryProjects);
  final AppDependencies dependencies = buildDependenciesWithRules(<Rule>[
    ...randomRules(random),
    ...randomOwnRules(random, project),
  ]);
  await tester.pumpWidget(const SizedBox.shrink());
  final AppNavigation navigation = await pumpApp(
    tester,
    size: randomProjectPageSize(random),
    route: ProjectRulesRoute(project.id),
    dependencies: dependencies,
  );
  return (
    navigation: navigation,
    dependencies: dependencies,
    project: project,
    applying: listApplyingRules(
      dependencies.ruleRepository.listRules(),
      project,
    ),
  );
}
