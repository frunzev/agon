import 'package:agent_orchestration/features/agents/talk_with_agon/agon_message_box.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_note.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_shown_page.dart';
import 'package:agent_orchestration/shared/agon/agon_item.dart';
import 'package:agent_orchestration/shared/agon/agon_stage.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/data/models/agon_chat.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/widgets/forms/composer_button.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/agon_item_arguments.dart';
import '../support/app_harness.dart';
import '../support/fakes/fake_agon_repository.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';
import 'main_agent_ui_world.dart';
import 'page_ui_steps.dart';
import 'pages_ui_steps.dart';

final List<MainAgentUiStep> mainAgentAskSteps = <MainAgentUiStep>[
  ...listPressSteps<MainAgentUiWorld>(),
  const MainAgentUiStep(
    pattern: 'the user opens an empty chat with Agon',
    handler: _openEmptyChat,
  ),
  const MainAgentUiStep(
    pattern: 'Agon gets the message {string}',
    handler: _checkMessage,
  ),
  const MainAgentUiStep(
    pattern: 'Agon works on {string}',
    handler: _keepAgonWorking,
  ),
  const MainAgentUiStep(
    pattern: 'the user presses stop in the message box of Agon',
    handler: _stopAgon,
  ),
  const MainAgentUiStep(pattern: 'Agon stops', handler: _checkStopped),
  const MainAgentUiStep(
    pattern: 'the agent of Agon fails with {string}',
    handler: _letAgonFail,
  ),
  const MainAgentUiStep(
    pattern: 'Agon writes the tasks {string} and {string}',
    handler: _letAgonWriteTasks,
  ),
  const MainAgentUiStep(
    pattern: 'Agon saves neither {string} nor {string}',
    handler: _checkTasksNotSaved,
  ),
  const MainAgentUiStep(
    pattern: 'Agon hears that both were stopped',
    handler: _checkAgonHearsOfStop,
  ),
  const MainAgentUiStep(
    pattern: 'the user opens the list of workspaces',
    handler: _openWorkspaces,
  ),
  const MainAgentUiStep(
    pattern: 'the message box of Agon holds {string}',
    handler: _checkDraft,
  ),
];

Future<void> _openEmptyChat(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openAgon();
  expect(world.dependencies.agonRepository.chat, isNull);
}

Future<void> _checkMessage(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.letAgonFinish();
  expect(readAgonRequests(world), captures.texts);
}

Future<void> _keepAgonWorking(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.agon.keepWorking();
  await world.writeToAgon(captures.texts.single);
  await pumpFrames(world.tester);
  expect(world.dependencies.agonRepository.chat?.turn, AgonTurn.working);
}

Future<void> _stopAgon(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) => stopAgon(world);

Future<void> _checkStopped(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.dependencies.agonRepository.chat?.turn, AgonTurn.stopped);
}

Future<void> _letAgonWriteTasks(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.answerWithActions(<JsonObject>[
    for (final String title in captures.texts)
      <String, Object?>{
        'command': 'create_task',
        ...buildAgonItemArguments(
          kind: AgonItemKind.task,
          title: title,
          dependencies: world.dependencies,
        ),
      },
  ]);
  await world.writeToAgon('write these tasks');
}

Future<void> _letAgonFail(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final FakeAgonRepository chat =
      world.dependencies.agonRepository as FakeAgonRepository;
  chat.failNow(captures.texts.single);
  await pumpFrames(world.tester);
}

Future<void> _checkTasksNotSaved(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.letAgonFinish();
  for (final Task saved in world.dependencies.taskRepository.listTasks()) {
    expect(captures.texts, isNot(contains(saved.title)));
  }
}

Future<void> _checkAgonHearsOfStop(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final AgonNote? note = readAgonNote(world.agon.receivedMessages.last);
  final List<AgonResult> stopped = (note! as AgonResultsNote).results;
  expect(stopped, hasLength(2));
  for (final AgonResult stoppedCommand in stopped) {
    expect(stoppedCommand.problem, stoppedByUserProblem);
  }
}

Future<void> _openWorkspaces(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openAppIfClosed();
  await openWorkspaces(world);
}

Future<void> _checkDraft(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.navigation.agonMessage.text.trim(), captures.texts.single);
}

Future<void> stopAgon(MainAgentUiWorld world) async {
  await pumpFrames(world.tester);
  await pressOn(
    world.tester,
    find.descendant(
      of: find.byType(AgonMessageBox),
      matching: find.byTooltip(stopAgentLabel),
    ),
  );
}

List<String> readAgonRequests(MainAgentUiWorld world) {
  return <String>[
    for (final String message in world.agon.receivedMessages)
      readUserWords(message),
  ];
}
