import 'package:agent_orchestration/features/agents/talk_with_agon/agon_message_box.dart';
import 'package:agent_orchestration/shared/chat/chat_composer.dart';
import 'package:agent_orchestration/shared/chat/chat_picture.dart';
import 'package:agent_orchestration/shared/chat/message_files.dart';
import 'package:agent_orchestration/shared/data/models/attached_file.dart';
import 'package:agent_orchestration/shared/data/rules/attached_files.dart';
import 'package:file_selector_platform_interface/file_selector_platform_interface.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import '../support/attached_file_samples.dart';
import '../support/picture_samples.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';
import 'task_window_page_steps.dart';
import 'task_window_ui_world.dart';

const String _filesFolder = '/files';
const String _messageText = 'look at this';

String _writeSpeechWithPicture(String fileName) {
  return writeAttachedFiles(
    text: _messageText,
    files: <AttachedFile>[
      AttachedFile(id: buildAttachedFileId(1), name: fileName),
    ],
  );
}

Future<void> _openTaskChat(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openTask(captures.texts.single);
}

Future<void> _openAgonChat(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.mainAgent.openAgon();
}

Finder _findOpenMessageBox(TaskWindowUiWorld world) {
  final Finder agonBox = find.byType(AgonMessageBox);
  return world.isTaskOpen ? find.byType(ChatComposer).first : agonBox;
}

Future<void> _addAsUser(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final String fileName = captures.texts.single;
  FileSelectorPlatform.instance = ScriptedFileSelector(<String>[
    '$_filesFolder/$fileName',
  ]);
  final Finder messageBox = _findOpenMessageBox(world);
  await world.tester.tap(
    find.descendant(of: messageBox, matching: find.byTooltip(addFileLabel)),
  );
  await pumpFrames(world.tester);
  await world.mainAgent.writeInFrame(messageBox, _messageText);
  await pumpFrames(world.tester);
}

Future<void> _addAsTaskAgent(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final String speech = _writeSpeechWithPicture(captures.texts.single);
  world.addLine('Said: $speech', null);
  world.showLatestLog();
  await pumpFrames(world.tester);
}

Future<void> _addAsAgon(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final String speech = _writeSpeechWithPicture(captures.texts.single);
  world.mainAgent.agon.answerNext(speech);
  await world.mainAgent.writeToAgon('Show me the login page');
  await pumpFrames(world.tester);
}

Future<void> _checkPictureInChat(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await decodePictures(world.tester);
  expect(findPictureInChat(captures.texts.single), findsOneWidget);
}

Future<void> _showPictureInTaskChat(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String title, String fileName] = captures.texts;
  world.addLine('Said: ${_writeSpeechWithPicture(fileName)}', null);
  await world.openTask(title);
  await decodePictures(world.tester);
  expect(findPictureInChat(fileName), findsOneWidget);
}

Future<void> _clickPicture(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.tester.tap(
    find.descendant(
      of: find.byType(ChatPicture),
      matching: find.byType(RawImage),
    ),
  );
  await pumpFrames(world.tester);
}

Future<void> _checkFullSize(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await decodePictures(world.tester);
  expect(findPictureInFullSize(captures.texts.single), findsOneWidget);
}

const List<TaskWindowUiStep> taskWindowPictureSteps = <TaskWindowUiStep>[
  TaskWindowUiStep(
    pattern: 'the user has the chat of {string} open',
    handler: _openTaskChat,
  ),
  TaskWindowUiStep(
    pattern: 'the user has the chat with Agon open',
    handler: _openAgonChat,
  ),
  TaskWindowUiStep(
    pattern: 'the user adds the screenshot {string} to the chat',
    handler: _addAsUser,
  ),
  TaskWindowUiStep(
    pattern: 'its agent adds the screenshot {string} to the chat',
    handler: _addAsTaskAgent,
  ),
  TaskWindowUiStep(
    pattern: 'Agon adds the screenshot {string} to the chat',
    handler: _addAsAgon,
  ),
  TaskWindowUiStep(
    pattern: 'the chat shows the picture {string} itself',
    handler: _checkPictureInChat,
  ),
  TaskWindowUiStep(
    pattern: 'the chat of {string} shows the picture {string}',
    handler: _showPictureInTaskChat,
  ),
  TaskWindowUiStep(
    pattern: 'the user clicks the picture',
    handler: _clickPicture,
  ),
  TaskWindowUiStep(
    pattern: 'the app shows {string} in full size',
    handler: _checkFullSize,
  ),
];
