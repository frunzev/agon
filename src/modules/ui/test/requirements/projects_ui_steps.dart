import 'package:agent_orchestration/shared/data/models/library.dart';
import 'package:agent_orchestration/shared/data/models/scope.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_group.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_row_main.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import '../support/form_finders.dart';
import 'gherkin/feature_model.dart' hide Rule;
import 'gherkin/scenario_running.dart';
import 'gherkin/step_pattern.dart';
import 'page_ui_steps.dart';
import 'project_icon_ui_steps.dart';
import 'projects_ui_world.dart';
import 'rule_page_ui_steps.dart';

typedef ProjectsUiStep = StepDefinition<ProjectsUiWorld>;

const String _otherProject = 'another project';
const String _ruleOfOtherProject = 'Only for the other project';

List<ProjectsUiStep> listProjectsSteps() {
  return <ProjectsUiStep>[
    ...rulePageSteps,
    ...projectIconSteps,
    const ProjectsUiStep(
      pattern: 'the project {string} follows {int} rules',
      handler: _addFollowedRules,
    ),
    const ProjectsUiStep(
      pattern: 'the project {string} has {int} rules on and {int} rule off',
      handler: _addRulesOnAndOff,
    ),
    const ProjectsUiStep(
      pattern: 'the rule {string} is only for the project {string}',
      handler: _addRuleOfOneProject,
    ),
    const ProjectsUiStep(
      pattern: 'the rule {string} is for all projects',
      handler: _addRuleOfAllProjects,
    ),
    const ProjectsUiStep(
      pattern: 'the rule {string} is off in the project {string}',
      handler: _addUnusedRule,
    ),
    const ProjectsUiStep(
      pattern: 'the user presses {string}',
      handler: _pressText,
    ),
    const ProjectsUiStep(
      pattern: 'the user opens the rules from the project {string}',
      handler: _openRules,
    ),
    const ProjectsUiStep(
      pattern: 'the user opens the project {string}',
      handler: _openProject,
    ),
    const ProjectsUiStep(
      pattern: 'the user turns {string} off on that page',
      handler: _turnRuleOff,
    ),
    const ProjectsUiStep(
      pattern: 'the app shows only rules that agents follow in {string}',
      handler: _checkOnlyFollowedRules,
    ),
    const ProjectsUiStep(
      pattern: 'the section {string} stays open',
      handler: _checkOpenSection,
    ),
    const ProjectsUiStep(
      pattern: '{string} is listed under {string}',
      handler: _checkRuleGroup,
    ),
    const ProjectsUiStep(
      pattern: 'agents of {string} no longer follow {string}',
      handler: _checkRuleIsOff,
    ),
    const ProjectsUiStep(
      pattern: 'the page does not show {string}',
      handler: _checkRuleIsNotShown,
    ),
    const ProjectsUiStep(
      pattern: 'the page shows one row {string} with {string}',
      handler: _checkRulesRow,
    ),
  ];
}

Future<void> _addFollowedRules(
  ProjectsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final String projectName = captures.texts.single;
  for (int i = 0; i < captures.numbers.single; i += 1) {
    if (i.isEven) {
      await world.addRuleOnlyFor('Own rule $i', projectName);
    } else {
      await world.addRule('Shared rule $i', const AllProjects());
    }
  }
  await world.addRuleOnlyFor(_ruleOfOtherProject, _otherProject);
}

Future<void> _addRulesOnAndOff(
  ProjectsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final String projectName = captures.texts.single;
  final int enabledCount = captures.numbers.first;
  final int disabledCount = captures.numbers.last;

  for (int i = 0; i < enabledCount; i += 1) {
    await world.addRuleOnlyFor('Rule on $i', projectName);
  }
  for (int i = 0; i < disabledCount; i += 1) {
    await world.addUnusedRuleFor('Rule off $i', projectName);
  }
}

Future<void> _addRuleOfOneProject(
  ProjectsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.addRuleOnlyFor(captures.texts.first, captures.texts.last);
}

Future<void> _addRuleOfAllProjects(
  ProjectsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.addRule(captures.texts.single, const AllProjects());
}

Future<void> _addUnusedRule(
  ProjectsUiWorld world,
  StepCaptures captures,
  DataTable table,
) => world.addUnusedRuleFor(captures.texts.first, captures.texts.last);

Future<void> _pressText(
  ProjectsUiWorld world,
  StepCaptures captures,
  DataTable table,
) => pressOn(world.tester, find.text(captures.texts.single));

Future<void> _openRules(
  ProjectsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openRules(captures.texts.single);
}

Future<void> _openProject(
  ProjectsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openProject(captures.texts.single);
}

Future<void> _turnRuleOff(
  ProjectsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final String title = captures.texts.single;
  await world.openRules('api');
  await tapVisible(world.tester, find.bySemanticsLabel('Use "$title" in api'));
  await pumpFrames(world.tester);
}

Future<void> _checkOnlyFollowedRules(
  ProjectsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.findRulesPage(), findsOneWidget);
  final List<Rule> rules = world.app.dependencies.ruleRepository.listRules();
  for (final Rule rule in rules) {
    expect(
      find.text(rule.title),
      rule.title == _ruleOfOtherProject ? findsNothing : findsOneWidget,
    );
  }
}

Future<void> _checkOpenSection(
  ProjectsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(
    world.app.navigation.currentRoute.section.label,
    captures.texts.single,
  );
}

Future<void> _checkRuleGroup(
  ProjectsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final Finder group = find.byWidgetPredicate(
    (Widget widget) =>
        widget is ListGroup && widget.label == captures.texts.last,
  );
  expect(
    find.descendant(of: group, matching: find.text(captures.texts.first)),
    findsOneWidget,
  );
}

Future<void> _checkRuleIsOff(
  ProjectsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.findRule(captures.texts.last).enabled, isFalse);
}

Future<void> _checkRuleIsNotShown(
  ProjectsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.findRulesPage(), findsOneWidget);
  expect(find.text(captures.texts.single), findsNothing);
}

Future<void> _checkRulesRow(
  ProjectsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final Finder row = find.byWidgetPredicate(
    (Widget widget) =>
        widget is ListRowMain && widget.title == captures.texts.first,
  );
  expect(row, findsOneWidget);
  expect(
    find.descendant(of: row, matching: find.text(captures.texts.last)),
    findsOneWidget,
  );
}
