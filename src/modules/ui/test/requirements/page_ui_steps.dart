import 'package:agent_orchestration/features/tasks/start_task/task_page.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/library.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:agent_orchestration/shared/widgets/app_icon_button.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import '../support/form_finders.dart';
import 'gherkin/feature_model.dart' hide Rule;
import 'gherkin/scenario_running.dart';
import 'gherkin/step_pattern.dart';
import 'main_agent_ui_world.dart';
import 'setting_saving_ui_steps.dart';

typedef NamedPageFinder = AppRoute Function(
  AppDependencies dependencies,
  String name,
);

const Map<String, NamedPageFinder> _pagesByKind = <String, NamedPageFinder>{
  'task': findNamedTaskPage,
  'runner': _findRunnerPage,
  'rule': _findRulePage,
  'skill': _findSkillPage,
  'workflow': _findWorkflowPage,
};

List<StepDefinition<World>> listPressSteps<World extends PageUiWorld>() {
  return <StepDefinition<World>>[
    ...listSavingSteps<World>(),
    StepDefinition<World>(
      pattern: 'the user presses {string}',
      handler: _press,
    ),
    StepDefinition<World>(
      pattern: 'the page shows {string}',
      handler: _checkShown,
    ),
    StepDefinition<World>(
      pattern: 'the page no longer shows {string}',
      handler: _checkNotShown,
    ),
    StepDefinition<World>(
      pattern: 'the page does not show {string}',
      handler: _checkNotShown,
    ),
    StepDefinition<World>(
      pattern: 'the page does not offer {string}',
      handler: _checkNotOffered,
    ),
  ];
}

List<StepDefinition<World>> listPageSteps<World extends PageUiWorld>() {
  return <StepDefinition<World>>[
    ...listPressSteps<World>(),
    StepDefinition<World>(
      pattern: 'the user opens the section {string}',
      handler: _openSection,
    ),
    for (final MapEntry<String, NamedPageFinder> page in _pagesByKind.entries)
      StepDefinition<World>(
        pattern: 'the user opens the page of the ${page.key} {string}',
        handler: _openPageFoundBy(page.value),
      ),
  ];
}

StepHandler<PageUiWorld> _openPageFoundBy(NamedPageFinder findPage) {
  return (PageUiWorld world, StepCaptures captures, DataTable table) => world
      .app
      .openApp(findPage(world.app.dependencies, captures.texts.single));
}

Future<void> _openSection(
  PageUiWorld world,
  StepCaptures captures,
  DataTable table,
) {
  final AppSection section = AppSection.values.singleWhere(
    (AppSection section) => section.label == captures.texts.single,
  );
  return world.app.openApp(SectionRoute(section));
}

Future<void> _press(
  PageUiWorld world,
  StepCaptures captures,
  DataTable table,
) => pressOn(world.app.tester, findPressable(captures.texts.single));

Future<void> _checkShown(
  PageUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(_findShownText(captures.texts.single), findsWidgets);
}

Future<void> _checkNotShown(
  PageUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(_findShownText(captures.texts.single), findsNothing);
}

Future<void> _checkNotOffered(
  PageUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(findPressable(captures.texts.single), findsNothing);
}

Finder _findShownText(String text) {
  return find.textContaining(text, findRichText: true);
}

Finder findPressable(String label) {
  return find.byWidgetPredicate(
    (Widget widget) =>
        (widget is AppButton && widget.label == label) ||
        (widget is AppIconButton && widget.label == label),
  );
}

Future<void> pressOn(WidgetTester tester, Finder button) async {
  await tapVisible(tester, button);
  await pumpFrames(tester);
}

Task findNamedTask(AppDependencies dependencies, String title) {
  return dependencies.taskRepository.listTasks().singleWhere(
    (Task task) => task.title == title,
  );
}

Device findNamedDevice(AppDependencies dependencies, String name) {
  return dependencies.deviceRepository.listDevices().singleWhere(
    (Device device) => device.name == name,
  );
}

Rule findNamedRule(AppDependencies dependencies, String title) {
  return dependencies.ruleRepository.listRules().singleWhere(
    (Rule rule) => rule.title == title,
  );
}

Skill findNamedSkill(AppDependencies dependencies, String name) {
  return dependencies.skillRepository.listSkills().singleWhere(
    (Skill skill) => skill.name == name,
  );
}

Workflow findNamedWorkflow(AppDependencies dependencies, String name) {
  return dependencies.workflowRepository.listWorkflows().singleWhere(
    (Workflow workflow) => workflow.name == name,
  );
}

AppRoute findNamedTaskPage(AppDependencies dependencies, String title) {
  return findTaskPage(
    task: findNamedTask(dependencies, title),
    taskRepository: dependencies.taskRepository,
  );
}

AppRoute _findRunnerPage(AppDependencies dependencies, String name) {
  return RunnerDetailRoute(findNamedDevice(dependencies, name).id);
}

AppRoute _findRulePage(AppDependencies dependencies, String title) {
  return RuleDetailRoute(findNamedRule(dependencies, title).id);
}

AppRoute _findSkillPage(AppDependencies dependencies, String name) {
  return SkillDetailRoute(findNamedSkill(dependencies, name).id);
}

AppRoute _findWorkflowPage(AppDependencies dependencies, String name) {
  return WorkflowDetailRoute(findNamedWorkflow(dependencies, name).id);
}
