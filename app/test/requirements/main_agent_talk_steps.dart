import 'package:agent_orchestration/agon/agon_item.dart';
import 'package:agent_orchestration/agon/agon_item_lookup.dart';
import 'package:agent_orchestration/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/screens/agon/agon_frame.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/shell/app_section.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/agon_item_arguments.dart';
import '../support/app_harness.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';
import 'main_agent_ui_world.dart';

Finder findInAgonChat(String text) {
  return find.descendant(
    of: find.byType(AgonFrame),
    matching: find.text(text),
  );
}

Future<void> saveScenarioTask(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.saveItem(AgonItemKind.task, captures.texts.single);
}

Future<void> tellAgonToOpen(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final AgonItem task = world.findItem('Fix login');
  world.answerWithActions(<JsonObject>[
    <String, Object?>{
      'command': 'open',
      'kind': task.kind.wireName,
      'id': task.id,
    },
  ]);
  await world.writeToAgon(captures.texts.single);
  await world.letAgonFinish();
}

Future<void> checkOpenTask(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final AgonItem task = world.findItem(captures.texts.single);
  expect(
    world.navigation.currentRoute,
    findAgonItemPage(item: task, dependencies: world.dependencies),
  );
  expect(find.text(captures.texts.single), findsWidgets);
}

Future<void> letAgonCreateTask(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final String title = captures.texts.single;
  world.answerWithActions(<JsonObject>[
    <String, Object?>{
      'command': 'create_task',
      ...buildAgonItemArguments(
        kind: AgonItemKind.task,
        title: title,
        dependencies: world.dependencies,
      ),
    },
  ]);
  await world.writeToAgon('make a task');
  await world.letAgonFinish();
  final Iterable<Task> created = world.dependencies.taskRepository
      .listTasks()
      .where((Task task) => task.title == title);
  world.rememberItem(
    title,
    AgonItem(
      kind: AgonItemKind.task,
      id: created.single.id.value,
      title: title,
    ),
  );
  world.navigation.openSection(const SectionRoute(AppSection.rules));
  await pumpFrames(world.tester);
}

Future<void> tapInAgonChat(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.tester.tap(findInAgonChat(captures.texts.single));
  await pumpFrames(world.tester);
}

Future<void> writeMessageToAgon(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.writeToAgon(captures.texts.single);
  await pumpFrames(world.tester);
}

Future<void> checkChatShows(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(findInAgonChat(captures.texts.single), findsOneWidget);
}
