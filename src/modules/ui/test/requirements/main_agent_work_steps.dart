import 'package:agent_orchestration/features/agents/talk_with_agon/agon_frame.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_item_lookup.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_work_screen.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/typed_text.dart';
import 'package:agent_orchestration/shared/agon/agon_item.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/agon_item_arguments.dart';
import '../support/app_harness.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';
import 'main_agent_page_steps.dart';
import 'main_agent_ui_world.dart';

const String _newItemTitle = 'Fix login';

Finder findTypedText(String text) {
  return find.byWidgetPredicate(
    (Widget widget) => widget is TypedText && widget.text == text,
  );
}

JsonObject buildCreatingAction(
  MainAgentUiWorld world,
  AgonItemKind kind,
  String title,
) {
  return <String, Object?>{
    'command': 'create_${kind.wireName}',
    ...buildAgonItemArguments(
      kind: kind,
      title: title,
      dependencies: world.dependencies,
    ),
  };
}

Future<void> _waitForWorkPage(MainAgentUiWorld world) {
  return world.pumpUntil(
    () => find.byType(AgonWorkScreen).evaluate().isNotEmpty,
    awaited: 'the page Agon works on',
  );
}

Future<void> startCreatingTask(MainAgentUiWorld world, String title) async {
  world.answerWithActions(<JsonObject>[
    buildCreatingAction(world, AgonItemKind.task, title),
  ]);
  await world.writeToAgon('make a task');
  await _waitForWorkPage(world);
}

Future<void> openSection(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final AppSection section = AppSection.values.firstWhere(
    (AppSection candidate) => candidate.label == captures.texts.single,
  );
  await world.openApp(SectionRoute(section));
}

MainAgentStepHandler startCreating(AgonItemKind kind) {
  return (
    MainAgentUiWorld world,
    StepCaptures captures,
    DataTable table,
  ) async {
    world.answerWithActions(<JsonObject>[
      buildCreatingAction(world, kind, _newItemTitle),
    ]);
    await world.writeToAgon('make it');
    await _waitForWorkPage(world);
  };
}

Future<void> checkOpenSection(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.navigation.currentRoute.section.label, captures.texts.single);
}

MainAgentStepHandler checkNewItemPage(AgonItemKind kind) {
  return (
    MainAgentUiWorld world,
    StepCaptures captures,
    DataTable table,
  ) async {
    expect(world.navigation.currentRoute, AgonWorkRoute(kind.section));
    expect(find.textContaining('New ${kind.wireName}'), findsWidgets);
    await world.letAgonFinish();
    expect(find.text(nameAgonItem(kind, _newItemTitle)), findsWidgets);
  };
}

Future<void> openEmptyApp(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openApp(const SectionRoute(AppSection.approvals));
}

Future<void> writeTitle(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await startCreatingTask(world, captures.texts.single);
}

Future<void> checkTitleBeingTyped(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final String title = captures.texts.single;
  final Finder titleField = findTypedText(title);
  expect(titleField, findsOneWidget);
  expect(
    find.descendant(of: titleField, matching: find.text(title)),
    findsNothing,
  );

  await world.pumpUntil(
    () => find
        .descendant(of: titleField, matching: find.text(title))
        .evaluate()
        .isNotEmpty,
    awaited: 'the whole title',
  );
  expect(world.navigation.currentRoute, isA<AgonWorkRoute>());
  await world.letAgonFinish();
}

Future<void> chooseProject(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final AgonItem project = await world.saveItem(
    AgonItemKind.project,
    captures.texts.single,
  );
  world.answerWithActions(<JsonObject>[
    <String, Object?>{
      'command': 'create_task',
      'task': buildAgonTask(
        title: _newItemTitle,
        projectId: project.id,
        dependencies: world.dependencies,
      ),
      'start': 'later',
    },
  ]);
  await world.writeToAgon('make a task');
  await _waitForWorkPage(world);
}

Future<void> checkProjectShown(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.pumpUntil(
    () => findTypedText(captures.texts.single).evaluate().isNotEmpty,
    awaited: 'the chosen project',
  );
  expect(world.navigation.currentRoute, isA<AgonWorkRoute>());
  await world.letAgonFinish();
}

Future<void> writeWholeTask(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openApp(const SectionRoute(AppSection.approvals));
  await startCreatingTask(world, captures.texts.single);
}

Future<void> letAgonSave(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.letAgonFinish();
}

Future<void> checkSavedTaskPage(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final String title = captures.texts.single;
  final Task saved = world.dependencies.taskRepository.listTasks().singleWhere(
    (Task task) => task.title == title,
  );
  final AppRoute page = findAgonItemPage(
    item: AgonItem(kind: AgonItemKind.task, id: saved.id.value, title: title),
    dependencies: world.dependencies,
  );

  expect(world.navigation.currentRoute, page);
  expect(find.byType(AgonWorkScreen), findsNothing);
  expect(find.text(title), findsWidgets);
}

Future<void> checkTaskListShows(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openApp(const SectionRoute(AppSection.tasks));
  expect(find.text(captures.texts.single), findsWidgets);
}

Future<void> openAgonChat(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openAgon();
}

Future<void> openNewTaskPage(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await startCreatingTask(world, _newItemTitle);
}

Future<void> checkChatStaysOpen(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.navigation.currentRoute, isA<AgonWorkRoute>());
  expect(find.byType(AgonFrame), findsOneWidget);
}

Future<void> checkChatCoversNoText(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final Rect chat = world.tester.getRect(find.byType(AgonFrame));
  while (world.navigation.currentRoute is AgonWorkRoute) {
    for (final Element typed in find.byType(RichText).evaluate()) {
      final Finder text = find.byWidget(typed.widget);
      final bool isOnWorkPage = find
          .ancestor(of: text, matching: find.byType(TypedText))
          .evaluate()
          .isNotEmpty;
      if (isOnWorkPage) {
        expect(world.tester.getRect(text).overlaps(chat), isFalse);
      }
    }
    await pumpFrames(world.tester);
  }
  await world.letAgonFinish();
}
