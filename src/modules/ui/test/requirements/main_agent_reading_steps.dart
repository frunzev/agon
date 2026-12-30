import 'package:agent_orchestration/features/agents/talk_with_agon/agon_frame.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_message_box.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/ask_agon_button.dart';
import 'package:agent_orchestration/features/tasks/run_task/task_run_screen.dart';
import 'package:agent_orchestration/shared/agon/agon_item.dart';
import 'package:agent_orchestration/shared/chat/chat_composer.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/library.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:flutter/material.dart' hide DataTable;
import 'package:flutter_test/flutter_test.dart';

import '../support/agon_item_arguments.dart';
import '../support/app_harness.dart';
import '../support/gallery/gallery_identifiers.dart';
import '../support/list_harness.dart';
import 'gherkin/feature_model.dart' hide Rule;
import 'gherkin/step_pattern.dart';
import 'main_agent_page_steps.dart';
import 'main_agent_task_chat_steps.dart';
import 'main_agent_ui_world.dart';

const String _savedItemTitle = 'Saved item';
const String _draftingOffer = 'Draft with';
const List<String> _changingButtons = <String>['Edit', 'Delete'];

Finder _findOutsideAgon(Finder wanted) {
  final Finder ofAgon = find.descendant(
    of: find.byType(AgonMessageBox),
    matching: wanted,
  );
  final Set<Element> others = wanted.evaluate().toSet().difference(
    ofAgon.evaluate().toSet(),
  );
  return find.byElementPredicate(others.contains);
}

Future<void> checkNoButton(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(find.text(captures.texts.single), findsNothing);
}

AppDependencies _buildDependenciesWithout(AgonItemKind kind) {
  return switch (kind) {
    AgonItemKind.task => buildDependenciesWithoutTasks(),
    AgonItemKind.job => buildDependenciesWithJobs(const <Task>[]),
    AgonItemKind.project => buildDependenciesWithProjects(const <Project>[]),
    AgonItemKind.workflow => buildDependenciesWithWorkflows(
      const <Workflow>[],
    ),
    AgonItemKind.skill => buildDependenciesWithSkills(const <Skill>[]),
    AgonItemKind.rule => buildDependenciesWithRules(const <Rule>[]),
  };
}

MainAgentStepHandler saveNone(AgonItemKind kind) {
  return (
    MainAgentUiWorld world,
    StepCaptures captures,
    DataTable table,
  ) async {
    world.replaceDependencies(_buildDependenciesWithout(kind));
  };
}

MainAgentStepHandler checkAsksAgonFor(AgonItemKind kind) {
  return (
    MainAgentUiWorld world,
    StepCaptures captures,
    DataTable table,
  ) async {
    expect(find.text('No ${kind.wireName}s yet'), findsOneWidget);
    expect(find.byType(AskAgonButton), findsOneWidget);
  };
}

Future<void> checkOffersAgon(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(find.byType(AgonFrame), findsNothing);
  await world.tester.tap(find.byType(AskAgonButton));
  await pumpFrames(world.tester);
  expect(find.byType(AgonFrame), findsOneWidget);
}

Future<void> openRunningTask(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final String title = captures.texts.single;
  await startTaskNamed(world, title);
  await world.openItem(world.findItem(title));
}

Future<void> checkNoButtons(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  for (final String button in captures.texts) {
    expect(find.text(button), findsNothing);
  }
}

Future<void> checkUserCanWriteToTaskAgent(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  const String message = 'use the staging server';
  await world.writeInFrame(find.byType(TaskRunScreen), message);
  await pumpFrames(world.tester);
  expect(find.text(message), findsOneWidget);
}

MainAgentStepHandler openPageOf(AgonItemKind kind) {
  return (
    MainAgentUiWorld world,
    StepCaptures captures,
    DataTable table,
  ) async {
    await world.openItem(await world.saveItem(kind, _savedItemTitle));
  };
}

List<String> _listSavedTexts(AgonItemKind kind) {
  final String name = nameAgonItem(kind, _savedItemTitle);
  return switch (kind) {
    AgonItemKind.task ||
    AgonItemKind.job ||
    AgonItemKind.rule => <String>[name, agonItemDetails],
    AgonItemKind.project => <String>[name, 'acme/$name'],
    AgonItemKind.workflow => <String>[name, 'build'],
    AgonItemKind.skill => <String>[
      name,
      agonItemDetails,
      agonItemInstructions,
    ],
  };
}

MainAgentStepHandler checkPageShowsSaved(AgonItemKind kind) {
  return (
    MainAgentUiWorld world,
    StepCaptures captures,
    DataTable table,
  ) async {
    for (final String savedText in _listSavedTexts(kind)) {
      expect(
        find.textContaining(savedText, findRichText: true),
        findsWidgets,
        reason: savedText,
      );
    }
  };
}

Future<void> checkOnlyForReading(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(_findOutsideAgon(find.byType(TextField)), findsNothing);
  for (final String button in _changingButtons) {
    expect(find.text(button), findsNothing);
  }
}

Future<void> openFirstSection(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openApp(SectionRoute(AppSection.values.first));
}

Future<void> checkNoSectionDrafts(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  for (final AppSection section in AppSection.values) {
    world.navigation.openSection(SectionRoute(section));
    await pumpFrames(world.tester);
    expect(
      find.textContaining(_draftingOffer),
      findsNothing,
      reason: section.label,
    );
  }
}

Future<void> checkWorkflowPagesHaveNoChat(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.navigation.openSection(const SectionRoute(AppSection.workflows));
  await pumpFrames(world.tester);
  expect(_findOutsideAgon(find.byType(ChatComposer)), findsNothing);

  world.navigation.openRoute(
    const WorkflowDetailRoute(GalleryWorkflowIds.featurePipeline),
  );
  await pumpFrames(world.tester);
  expect(_findOutsideAgon(find.byType(ChatComposer)), findsNothing);
}
