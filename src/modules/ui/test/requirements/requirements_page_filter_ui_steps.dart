import 'package:agent_orchestration/features/projects/review_requirements/requirement_row.dart';
import 'package:agent_orchestration/features/projects/review_requirements/requirement_scenarios.dart';
import 'package:agent_orchestration/features/projects/review_requirements/requirement_text.dart';
import 'package:agent_orchestration/shared/data/models/requirement_review.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'gherkin/step_pattern.dart';
import 'page_ui_steps.dart';
import 'requirements_page_ui_world.dart';

const String _approveLabel = 'Approve';
const AgentFindings _oneCheck = AgentFindings(checks: 1, tests: 0);

const List<StepDefinition<RequirementsPageUiWorld>>
requirementsPageFilterSteps = <StepDefinition<RequirementsPageUiWorld>>[
  StepDefinition<RequirementsPageUiWorld>(
    pattern: 'the feature {string} has the scenario {string}',
    handler: _addScenarioToFeature,
  ),
  StepDefinition<RequirementsPageUiWorld>(
    pattern: 'the folder {string} has the scenario {string}',
    handler: _addScenarioToFolder,
  ),
  StepDefinition<RequirementsPageUiWorld>(
    pattern: 'the user approves {string} of the folder {string}',
    handler: _approveInFolder,
  ),
  StepDefinition<RequirementsPageUiWorld>(
    pattern: 'the scenario {string} of the folder {string} is approved',
    handler: _checkApprovedInFolder,
  ),
  StepDefinition<RequirementsPageUiWorld>(
    pattern: 'the scenario {string} of the folder {string} is not approved',
    handler: _checkNotApprovedInFolder,
  ),
  StepDefinition<RequirementsPageUiWorld>(
    pattern: 'the repository {string} has the scenario {string}',
    handler: _addScenarioToRepository,
  ),
  StepDefinition<RequirementsPageUiWorld>(
    pattern: 'the scenario {string} has the importance {string}',
    handler: _addImportantScenario,
  ),
  StepDefinition<RequirementsPageUiWorld>(
    pattern: 'an agent checked the scenario {string}',
    handler: _addCheckedScenario,
  ),
];

RequirementImportance findNamedImportance(String label) {
  return RequirementImportance.values.singleWhere(
    (RequirementImportance importance) => labelImportance(importance) == label,
  );
}

Future<void> _addScenarioToFeature(
  RequirementsPageUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String feature, String title] = captures.texts;
  world.addScenario(title, path: 'requirements/$feature');
}

Future<void> _addScenarioToFolder(
  RequirementsPageUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String folder, String title] = captures.texts;
  world.addScenario(title, path: _nameFeatureFile(folder));
}

String _nameFeatureFile(String folder) {
  return '$folder/${folder.split('/').last}.feature';
}

Finder _findInFolder(String folder, String text) {
  return find.descendant(
    of: find.byWidgetPredicate(
      (Widget widget) =>
          widget is RequirementRow &&
          widget.scenario.path == _nameFeatureFile(folder),
    ),
    matching: find.text(text),
  );
}

Future<void> _approveInFolder(
  RequirementsPageUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String title, String folder] = captures.texts;
  await world.openPage();
  await pressOn(world.tester, _findInFolder(folder, title).first);
  await pressOn(world.tester, _findInFolder(folder, _approveLabel));
}

Future<void> _checkApprovedInFolder(
  RequirementsPageUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [_, String folder] = captures.texts;
  expect(_findInFolder(folder, approvedText), findsOneWidget);
}

Future<void> _checkNotApprovedInFolder(
  RequirementsPageUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [_, String folder] = captures.texts;
  expect(_findInFolder(folder, notApprovedText), findsOneWidget);
}

Future<void> _addScenarioToRepository(
  RequirementsPageUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String repositoryPath, String title] = captures.texts;
  world.addScenario(
    title,
    repositoryAddress: world.findRepositoryAddress(repositoryPath),
  );
}

Future<void> _addImportantScenario(
  RequirementsPageUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String title, String importance] = captures.texts;
  world.addScenario(title);
  await world.setImportance(title, findNamedImportance(importance));
}

Future<void> _addCheckedScenario(
  RequirementsPageUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.addScenario(captures.texts.single, findings: _oneCheck);
}
