import 'package:agent_orchestration/data/gallery/gallery_moments.dart';
import 'package:agent_orchestration/data/models/agent_kind.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/data/rules/agent_conversation.dart';
import 'package:agent_orchestration/presentation/message_box_notes.dart';
import 'package:agent_orchestration/screens/chat/chat_message_views.dart';
import 'package:agent_orchestration/screens/chat/slash_command_list.dart';
import 'package:agent_orchestration/screens/chat/unsent_message_note.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import '../support/chat_composer_harness.dart';
import '../support/run_copies.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';
import 'task_window_page_steps.dart';
import 'task_window_ui_world.dart';

const String _openedTask = 'Fix login';
const String _silentServerProblem = 'the app server does not answer';
const List<String> _codexCommands = <String>['diff', 'review'];
const String _claudeCodeOnlyCommand = '/compact';

Finder _findInUserMessage(String text) {
  return find.descendant(
    of: find.byType(UserMessageView),
    matching: find.text(text),
  );
}

Future<void> _saveSentMessage(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.chat.add(
    ChatMessage(
      at: galleryNow,
      author: ChatAuthor.you,
      text: captures.texts.single,
      isError: false,
      waitingToSend: false,
    ),
  );
}

Future<void> _receiveMessage(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openTask(_openedTask);
  expect(_findInUserMessage(world.chat.single.text), findsOneWidget);
  expect(_findInUserMessage(readMessageText), findsNothing);

  final List<ChatMessage> readChat = markMessagesRead(
    chat: world.chat,
    readCount: world.chat.length,
    at: galleryNow,
  );
  world.live.taskRepository.showRun(
    copyRunWithChat(world.openedRun, readChat),
  );
  await pumpFrames(world.tester);
}

Future<void> _checkMessageIsRead(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(_findInUserMessage(readMessageText), findsOneWidget);
}

Future<void> _silenceAppServer(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.messageRefusal.problem = PeopleFacingRefusal(_silentServerProblem);
}

Future<void> _writeInChatBox(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.tester.enterText(findComposerField(), captures.texts.single);
  await world.tester.pump();
  await tapSendButton(world.tester);
}

Future<void> _checkUnsentReason(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(
    find.text(describeUnsentMessage(_silentServerProblem)),
    findsOneWidget,
  );
}

Future<void> _checkKeptText(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(
    readComposerInput(world.tester).controller.text,
    captures.texts.single,
  );
}

Future<void> _sendAgain(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final String message = readComposerInput(world.tester).controller.text;
  world.messageRefusal.problem = null;
  await world.tester.tap(find.text(captures.texts.single));
  await pumpFrames(world.tester);

  expect(world.messageRefusal.attempts, 2);
  expect(_findInUserMessage(message), findsOneWidget);
  expect(find.byType(UnsentMessageNote), findsNothing);
  expect(readComposerInput(world.tester).controller.text, isEmpty);
}

Future<void> _workWithCodex(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.agent = AgentKind.codex;
  world.slashCommands = _codexCommands;
}

Future<void> _typeInChatBox(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openTask(_openedTask);
  await world.tester.enterText(findComposerField(), captures.texts.single);
  await pumpFrames(world.tester);
}

Future<void> _checkCodexCommands(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final SlashCommandList list = world.tester.widget(
    find.byType(SlashCommandList),
  );
  expect(list.commands, <String>[
    for (final String command in _codexCommands) '/$command',
  ]);
}

Future<void> _checkNoClaudeCodeCommand(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(find.text(_claudeCodeOnlyCommand), findsNothing);
}

const List<TaskWindowUiStep> taskWindowMessageSteps = <TaskWindowUiStep>[
  TaskWindowUiStep(
    pattern: 'the user wrote {string} to a working agent',
    handler: _saveSentMessage,
  ),
  TaskWindowUiStep(
    pattern: 'the agent receives the message',
    handler: _receiveMessage,
  ),
  TaskWindowUiStep(
    pattern: 'the message shows as read in the chat',
    handler: _checkMessageIsRead,
  ),
  TaskWindowUiStep(
    pattern: 'the app server does not answer',
    handler: _silenceAppServer,
  ),
  TaskWindowUiStep(
    pattern: 'the user writes {string} in the chat box',
    handler: _writeInChatBox,
  ),
  TaskWindowUiStep(
    pattern: 'the message box says why the message was not sent',
    handler: _checkUnsentReason,
  ),
  TaskWindowUiStep(
    pattern: 'it still holds {string}',
    handler: _checkKeptText,
  ),
  TaskWindowUiStep(
    pattern: 'tapping {string} sends it again',
    handler: _sendAgain,
  ),
  TaskWindowUiStep(
    pattern: 'the agent of {string} is Codex',
    handler: _workWithCodex,
  ),
  TaskWindowUiStep(
    pattern: 'the user types {string} in the chat box',
    handler: _typeInChatBox,
  ),
  TaskWindowUiStep(
    pattern: 'the app lists the slash commands Codex offers',
    handler: _checkCodexCommands,
  ),
  TaskWindowUiStep(
    pattern: 'the list has no command that only Claude Code offers',
    handler: _checkNoClaudeCodeCommand,
  ),
];
