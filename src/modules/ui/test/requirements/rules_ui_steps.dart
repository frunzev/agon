import 'package:agent_orchestration/features/agents/edit_rules/rule_switch.dart';
import 'package:agent_orchestration/shared/agon/agon_item.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/widgets/lists/responsive_list.dart';
import 'package:agent_orchestration/shared/widgets/page_header.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';
import 'main_agent_ui_world.dart';
import 'page_ui_steps.dart';

final List<MainAgentUiStep> rulesSteps = <MainAgentUiStep>[
  ...listPageSteps<MainAgentUiWorld>(),
  const MainAgentUiStep(pattern: 'the rule {string} is on', handler: _checkOn),
  const MainAgentUiStep(
    pattern: 'the rule {string} is off',
    handler: _checkOff,
  ),
  const MainAgentUiStep(
    pattern: 'the user switches the rule {string}',
    handler: _switchRule,
  ),
  const MainAgentUiStep(
    pattern: 'agents no longer follow {string}',
    handler: _checkOff,
  ),
  const MainAgentUiStep(pattern: 'agents follow {string}', handler: _checkOn),
  const MainAgentUiStep(
    pattern: 'the user opens the rules of the project {string}',
    handler: _openProjectRules,
  ),
  const MainAgentUiStep(
    pattern: 'the list of rules fills the page',
    handler: _checkRulesFillPage,
  ),
];

Future<void> _checkOn(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(isRuleOn(world, captures.texts.single), isTrue);
}

Future<void> _checkOff(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(isRuleOn(world, captures.texts.single), isFalse);
}

Future<void> _switchRule(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) => switchRule(world, captures.texts.single);

Future<void> _openProjectRules(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) => openProjectRules(world, captures.texts.single);

Future<void> openProjectRules(MainAgentUiWorld world, String name) async {
  final AgonItem project = await world.saveItem(AgonItemKind.project, name);
  await world.openApp(ProjectRulesRoute(ProjectId(project.id)));
}

Future<void> _checkRulesFillPage(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async => expectRulesFillPage(world);

void expectRulesFillPage(MainAgentUiWorld world) {
  final Rect header = world.tester.getRect(find.byType(PageHeader));
  final Finder lists = find.byType(ResponsiveList);
  expect(lists, findsWidgets);

  for (int i = 0; i < lists.evaluate().length; i += 1) {
    final Rect list = world.tester.getRect(lists.at(i));
    expect(list.left, header.left);
    expect(list.right, header.right);
  }
}

bool isRuleOn(MainAgentUiWorld world, String title) {
  return findNamedRule(world.dependencies, title).enabled;
}

Future<void> switchRule(MainAgentUiWorld world, String title) {
  return pressOn(
    world.tester,
    find.byWidgetPredicate(
      (Widget widget) => widget is RuleSwitch && widget.rule.title == title,
    ),
  );
}
