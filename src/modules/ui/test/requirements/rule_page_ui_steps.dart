import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/screens/back_link_steps.dart';
import 'gherkin/feature_model.dart' hide Rule;
import 'gherkin/scenario_running.dart';
import 'gherkin/step_pattern.dart';
import 'projects_ui_world.dart';

const SectionRoute _allRulesRoute = SectionRoute(AppSection.rules);

const List<StepDefinition<ProjectsUiWorld>> rulePageSteps =
    <StepDefinition<ProjectsUiWorld>>[
      StepDefinition<ProjectsUiWorld>(
        pattern: 'the user opens the page of all rules',
        handler: _openAllRules,
      ),
      StepDefinition<ProjectsUiWorld>(
        pattern: 'the way back leads to the rules of the project {string}',
        handler: _checkWayBackToProject,
      ),
      StepDefinition<ProjectsUiWorld>(
        pattern: 'the way back leads to all rules',
        handler: _checkWayBackToAllRules,
      ),
    ];

Future<void> _openAllRules(
  ProjectsUiWorld world,
  StepCaptures captures,
  DataTable table,
) => world.app.openApp(_allRulesRoute);

Future<void> _checkWayBackToProject(
  ProjectsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final ProjectId projectId = await world.findOrAddProject(
    captures.texts.single,
  );

  await tapBackLink(world.tester);

  expect(world.app.navigation.currentRoute, ProjectRulesRoute(projectId));
}

Future<void> _checkWayBackToAllRules(
  ProjectsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await tapBackLink(world.tester);

  expect(world.app.navigation.currentRoute, _allRulesRoute);
}
