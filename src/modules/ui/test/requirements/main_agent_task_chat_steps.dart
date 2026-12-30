import 'package:agent_orchestration/features/agents/talk_with_agon/agon_frame.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_writing_bar.dart';
import 'package:agent_orchestration/shared/agon/agon_item.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/chat/chat_message_views.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/rules/agon_messages.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';
import 'main_agent_ui_world.dart';
import 'main_agent_work_steps.dart';

const String _agonMessage = 'use OAuth for the login';
const String _userMessage = 'keep the old password page';

Finder _findTaskMessage(String text) {
  return find.ancestor(
    of: find.text(text),
    matching: find.byType(UserMessageView),
  );
}

Finder _findAgonSignature(String message) {
  return find.descendant(
    of: _findTaskMessage(message),
    matching: find.text(agonAuthorText),
  );
}

Future<RunId> startTaskNamed(MainAgentUiWorld world, String title) async {
  final AgonItem task = await world.saveItem(AgonItemKind.task, title);
  final Run run = await world.dependencies.taskRepository.startTask(
    TaskId(task.id),
  );
  return run.id;
}

RunId _findOnlyRun(MainAgentUiWorld world, String title) {
  return world.dependencies.taskRepository
      .listRuns(TaskId(world.findItem(title).id))
      .single
      .id;
}

Future<void> letAgonWriteToTaskAgent(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final RunId runId = await startTaskNamed(world, captures.texts.single);
  world.answerWithActions(<JsonObject>[
    <String, Object?>{
      'command': 'send_chat_message',
      'run_id': runId.value,
      'text': _agonMessage,
    },
  ]);
  await world.writeToAgon('tell the agent to use OAuth');
  await world.pumpUntil(
    () => world.navigation.currentRoute == TaskRunRoute(runId),
    awaited: 'the chat of the task',
  );
}

Future<void> checkOpenTaskChat(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final String title = captures.texts.single;
  expect(
    world.navigation.currentRoute,
    TaskRunRoute(_findOnlyRun(world, title)),
  );
  expect(find.text(title), findsWidgets);
}

Future<void> checkMessageTypedAndSent(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.tester.pump();
  expect(find.text(agonWritingText), findsOneWidget);
  expect(findTypedText(_agonMessage), findsOneWidget);
  expect(_findTaskMessage(_agonMessage), findsNothing);
  final Rect writing = world.tester.getRect(find.byType(AgonWritingBar));
  final Rect chat = world.tester.getRect(find.byType(AgonFrame));
  expect(writing.overlaps(chat), isFalse);

  await world.letAgonFinish();
  expect(find.text(agonWritingText), findsNothing);
  expect(_findTaskMessage(_agonMessage), findsOneWidget);
}

Future<void> writeAsUserAndAgon(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final RunId runId = await startTaskNamed(world, captures.texts.single);
  await world.dependencies.chatRepository.sendMessage(runId, _userMessage);
  await world.dependencies.chatRepository.sendMessage(
    runId,
    signAsAgon(_agonMessage),
  );
}

Future<void> openTaskChat(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openApp(
    TaskRunRoute(_findOnlyRun(world, captures.texts.single)),
  );
  await pumpFrames(world.tester);
}

Future<void> checkMessageAuthors(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(_findTaskMessage(_userMessage), findsOneWidget);
  expect(_findAgonSignature(_userMessage), findsNothing);
  expect(_findTaskMessage(_agonMessage), findsOneWidget);
  expect(_findAgonSignature(_agonMessage), findsOneWidget);
}
