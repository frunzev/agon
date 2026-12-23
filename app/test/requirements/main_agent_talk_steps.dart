import 'package:agent_orchestration/agon/agon_item.dart';
import 'package:agent_orchestration/agon/agon_item_lookup.dart';
import 'package:agent_orchestration/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/data/models/agon_placement.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/screens/agon/agon_frame.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/shell/app_section.dart';
import 'package:flutter/widgets.dart';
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

Future<void> _choosePlacement(
  MainAgentUiWorld world,
  AgonPlacement placement,
) {
  return world.dependencies.agonPlacementStore.savePlacement(placement);
}

Future<void> choosePopup(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await _choosePlacement(world, AgonPlacement.popup);
}

Future<void> choosePanel(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await _choosePlacement(world, AgonPlacement.panel);
}

Future<void> chooseBoth(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await _choosePlacement(world, AgonPlacement.both);
}

Future<void> openAgonFromASection(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openApp(const SectionRoute(AppSection.approvals));
  await world.openAgon();
}

List<Rect> _listFrames(MainAgentUiWorld world) {
  return <Rect>[
    for (final Element frame in find.byType(AgonFrame).evaluate())
      world.tester.getRect(find.byWidget(frame.widget)),
  ];
}

bool _isPanel(Rect frame) {
  return frame.top == 0 && frame.bottom == desktopSize.height;
}

Future<void> checkPopupOnly(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final List<Rect> frames = _listFrames(world);
  expect(frames, hasLength(1));
  expect(_isPanel(frames.single), isFalse);
}

Future<void> checkPanelOnly(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final List<Rect> frames = _listFrames(world);
  expect(frames, hasLength(1));
  expect(_isPanel(frames.single), isTrue);
  expect(frames.single.right, desktopSize.width);
}

Future<void> checkPopupAndPanel(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final List<Rect> frames = _listFrames(world);
  expect(frames, hasLength(2));
  expect(frames.where(_isPanel), hasLength(1));
  expect(frames.first.overlaps(frames.last), isFalse);
}

Future<void> checkSectionStaysOpen(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(
    world.navigation.currentRoute,
    const SectionRoute(AppSection.approvals),
  );
}

Future<void> writeInPopup(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openAgon();
  final Finder popup = find.byType(AgonFrame).first;
  await world.writeInFrame(popup, captures.texts.single);
  await pumpFrames(world.tester);
}

Future<void> checkBothFramesShow(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(find.byType(AgonFrame), findsNWidgets(2));
  expect(findInAgonChat(captures.texts.single), findsNWidgets(2));
}

Future<void> writeMessageToAgon(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.writeToAgon(captures.texts.single);
  await pumpFrames(world.tester);
}

Future<void> closeAndReopenAgon(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.tester.tap(findInAgonChat('Close'));
  await pumpFrames(world.tester);
  expect(find.byType(AgonFrame), findsNothing);
  await world.openAgon();
}

Future<void> checkChatShows(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(findInAgonChat(captures.texts.single), findsOneWidget);
}
