import 'dart:async';

import 'package:agent_orchestration/features/agents/talk_with_agon/agon_interruption.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_item_card.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_note.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_session.dart';
import 'package:agent_orchestration/shared/agon/agon_item.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import '../support/fakes.dart';
import '../support/scripted_agon.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';
import 'main_agent_ui_world.dart';
import 'main_agent_work_steps.dart';

const int _savesUntilTheSecondTask = 2;
const int _endlessLosses = 1000;
const int _requestAndResults = 2;
const List<String> _taskTitles = <String>[
  'Fix login',
  'Fix logout',
  'Fix signup',
];

const List<MainAgentUiStep> mainAgentRestartSteps = <MainAgentUiStep>[
  MainAgentUiStep(
    pattern:
        'the app was closed before Agon answered with the new task {string}',
    handler: _closeBeforeTheAnswer,
  ),
  MainAgentUiStep(
    pattern:
        'the app was closed while it saved the second of the tasks '
        '{string}, {string} and {string}',
    handler: _closeInTheSecondTask,
  ),
  MainAgentUiStep(pattern: 'the app starts again', handler: _startAppAgain),
  MainAgentUiStep(
    pattern: 'the app started again and Agon tried to go on by itself',
    handler: _startAgainWhileAgonGoesOn,
  ),
  MainAgentUiStep(
    pattern: 'the user tells Agon to do it now',
    handler: _tellAgonToDoItNow,
  ),
  MainAgentUiStep(
    pattern:
        "the app saved Agon's new task {string} and then the app server "
        'went away',
    handler: _loseServerAfterTheTask,
  ),
  MainAgentUiStep(
    pattern: 'the app server is back',
    handler: _bringServerBack,
  ),
  MainAgentUiStep(
    pattern: 'Agon hears that {string} is done',
    handler: _checkHeardAsDone,
  ),
  MainAgentUiStep(
    pattern: 'Agon hears once that {string} is done',
    handler: _checkHeardOnceAsDone,
  ),
  MainAgentUiStep(
    pattern: 'Agon hears that nobody knows whether {string} is done',
    handler: _checkHeardAsUnknown,
  ),
  MainAgentUiStep(
    pattern: 'Agon hears that {string} is not done',
    handler: _checkHeardAsUndone,
  ),
  MainAgentUiStep(
    pattern: 'the chat shows the new task {string}',
    handler: _checkNewTaskShown,
  ),
];

Future<void> _closeBeforeTheAnswer(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.agon.keepWorking();
  await world.writeToAgon('make a task');
  await pumpFrames(world.tester);
  await _closeApp(world);
  _findChat(world).answerNow(_writeCreatingAnswer(world, captures.texts));
}

Future<void> _closeInTheSecondTask(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  _findProgressStore(world).endAppAfterSaves(_savesUntilTheSecondTask);
  world.agon.answerNext(_writeCreatingAnswer(world, captures.texts));
  await world.writeToAgon('make the tasks');
  await waitForTask(world, captures.texts[1]);
  await _closeApp(world);
}

Future<void> _startAppAgain(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openApp(const SectionRoute(AppSection.tasks));
  final AgonSession session = AgonSession(dependencies: world.dependencies);
  unawaited(session.reportAfterRestart(world.navigation));
  await world.openAgon();
  await world.letAgonFinish();
}

Future<void> _startAgainWhileAgonGoesOn(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.agon.answerNext(
    _writeCreatingAnswer(world, <String>[_taskTitles.first]),
  );
  await _startAppAgain(world, captures, table);
  expect(_listTitles(world), isNot(contains(_taskTitles.first)));
}

Future<void> _tellAgonToDoItNow(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.agon.answerNext(
    _writeCreatingAnswer(world, <String>[_taskTitles.first]),
  );
  await world.writeToAgon('yes, do it now');
  await waitForTask(world, _taskTitles.first);
  await world.letAgonFinish();
}

Future<void> _loseServerAfterTheTask(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.agon.answerNext(_writeCreatingAnswer(world, captures.texts));
  await world.writeToAgon('make the task');
  _findChat(world).sends.lossesLeft = _endlessLosses;
  await waitForTask(world, captures.texts.single);
}

Future<void> _bringServerBack(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  _findChat(world).sends.lossesLeft = 0;
  await world.letAgonFinish();
}

Future<void> _checkHeardOnceAsDone(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await _checkHeardAsDone(world, captures, table);
  expect(world.agon.receivedMessages, hasLength(_requestAndResults));
}

Future<void> _checkHeardAsDone(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final String title = captures.texts.single;
  final AgonResult result = _findHeardResult(world, title);
  expect(result.problem, isNull);
  expect(result.item!.title, title);
}

Future<void> _checkHeardAsUnknown(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final AgonResult result = _findHeardResult(world, captures.texts.single);
  expect(result.problem, AgonInterruption.closedDuring.problem);
}

Future<void> _checkHeardAsUndone(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final String title = captures.texts.single;
  final AgonResult result = _findHeardResult(world, title);
  expect(result.problem, AgonInterruption.closedBefore.problem);
  expect(_listTitles(world), isNot(contains(title)));
}

Future<void> _checkNewTaskShown(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final Finder card = find.widgetWithText(AgonItemCard, captures.texts.single);
  expect(card, findsOneWidget);
}

Future<void> _closeApp(MainAgentUiWorld world) async {
  await world.tester.pumpWidget(const SizedBox.shrink());
  _findProgressStore(world).startAppAgain();
  world.dependencies.agonStage.finishCarryingOut();
}

Future<void> waitForTask(MainAgentUiWorld world, String title) async {
  await world.pumpUntil(
    () => _listTitles(world).contains(title),
    awaited: 'the task $title',
  );
  await pumpFrames(world.tester);
}

String _writeCreatingAnswer(MainAgentUiWorld world, List<String> titles) {
  return writeAgonReply('Doing it now.', <JsonObject>[
    for (final String title in titles)
      buildCreatingAction(world, AgonItemKind.task, title),
  ]);
}

FakeAgonRepository _findChat(MainAgentUiWorld world) {
  return world.dependencies.agonRepository as FakeAgonRepository;
}

FakeAgonProgressStore _findProgressStore(MainAgentUiWorld world) {
  return world.dependencies.agonProgressStore as FakeAgonProgressStore;
}

AgonResult _findHeardResult(MainAgentUiWorld world, String title) {
  final AgonNote? note = readAgonNote(world.agon.receivedMessages.last);
  final List<AgonResult> results = (note! as AgonResultsNote).results;
  return results[_taskTitles.indexOf(title)];
}

List<String> _listTitles(MainAgentUiWorld world) {
  return <String>[
    for (final Task task in world.dependencies.taskRepository.listTasks())
      task.title,
  ];
}
