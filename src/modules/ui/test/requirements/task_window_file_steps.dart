import 'package:agent_orchestration/features/tasks/run_task/run_message_box.dart';
import 'package:agent_orchestration/shared/chat/chat_composer.dart';
import 'package:agent_orchestration/shared/chat/chat_message_views.dart';
import 'package:agent_orchestration/shared/chat/file_chips.dart';
import 'package:agent_orchestration/shared/chat/message_files.dart';
import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/shared/data/rules/attached_files.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:file_selector_platform_interface/file_selector_platform_interface.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import '../support/attached_file_samples.dart';
import '../support/chat_composer_harness.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';
import 'task_window_page_steps.dart';
import 'task_window_ui_world.dart';

const String _filesFolder = '/files';
const String _tooLargeProblem = 'recording.mov is larger than 10 MB';

Finder _findInBox(Finder part) {
  return find.descendant(of: find.byType(ChatComposer), matching: part);
}

Future<void> _addFiles(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  FileSelectorPlatform.instance = ScriptedFileSelector(<String>[
    for (final String name in captures.texts) '$_filesFolder/$name',
  ]);
  await world.tester.tap(find.byTooltip(addFileLabel));
  await pumpFrames(world.tester);
}

Future<void> _removeFile(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.tester.tap(find.byTooltip('Remove ${captures.texts.single}'));
  await pumpFrames(world.tester);
}

Future<void> _checkFilesInBox(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final FileChips chips = world.tester.widget(
    _findInBox(find.byType(FileChips)),
  );
  expect(chips.files.map((file) => file.name), captures.texts);
  for (final String name in captures.texts) {
    expect(_findInBox(find.text(name)), findsOneWidget);
  }
}

Future<void> _startMessage(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.tester.enterText(
    findComposerField().last,
    captures.texts.single,
  );
  await pumpFrames(world.tester);
}

Future<void> _lookElsewhere(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final AppRoute taskPage = world.navigation.currentRoute;
  world.navigation.openSection(const SectionRoute(AppSection.tasks));
  await pumpFrames(world.tester);
  expect(find.byType(RunMessageBox), findsNothing);
  world.navigation.openRoute(taskPage);
  await pumpFrames(world.tester);
}

Future<void> _checkStartedMessage(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(
    find.descendant(
      of: find.byType(RunMessageBox),
      matching: find.text(captures.texts.single),
    ),
    findsOneWidget,
  );
}

Future<void> _checkNoFileInBox(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(_findInBox(find.byType(FileChips)), findsNothing);
}

Future<void> _checkNothingSent(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.messageRefusal.attempts, 0);
}

Future<void> _checkSentFile(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String text, String fileName] = captures.texts;
  final Finder message = find.byType(UserMessageView).last;
  for (final String shown in <String>[text, fileName]) {
    expect(
      find.descendant(of: message, matching: find.text(shown)),
      findsOneWidget,
    );
  }

  final MessageContent sent = readAttachedFiles(
    world.dependencies.chatRepository
        .findConversation(world.openedRun.id)
        .messages
        .last
        .text,
  );
  expect(sent.text, text);
  expect(sent.files.single.name, fileName);
}

Future<void> _refuseLargeFile(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.fileRefusal.problem = PeopleFacingRefusal(_tooLargeProblem);
}

Future<void> _checkFileProblem(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(_findInBox(find.textContaining('larger than 10 MB')), findsOneWidget);
}

const List<TaskWindowUiStep> taskWindowFileSteps = <TaskWindowUiStep>[
  TaskWindowUiStep(
    pattern: 'the user adds the file {string}',
    handler: _addFiles,
  ),
  TaskWindowUiStep(
    pattern: 'the user added the files {string} and {string}',
    handler: _addFiles,
  ),
  TaskWindowUiStep(
    pattern: 'the user removes the file {string}',
    handler: _removeFile,
  ),
  TaskWindowUiStep(
    pattern: 'the message box holds the file {string}',
    handler: _checkFilesInBox,
  ),
  TaskWindowUiStep(
    pattern: 'the message box holds only the file {string}',
    handler: _checkFilesInBox,
  ),
  TaskWindowUiStep(
    pattern: 'the user started the message {string}',
    handler: _startMessage,
  ),
  TaskWindowUiStep(
    pattern: 'the user looks at the list of tasks and comes back',
    handler: _lookElsewhere,
  ),
  TaskWindowUiStep(
    pattern: 'the message box still holds {string}',
    handler: _checkStartedMessage,
  ),
  TaskWindowUiStep(
    pattern: 'the message box still holds the files {string} and {string}',
    handler: _checkFilesInBox,
  ),
  TaskWindowUiStep(
    pattern: 'the message box holds no file',
    handler: _checkNoFileInBox,
  ),
  TaskWindowUiStep(pattern: 'nothing is sent yet', handler: _checkNothingSent),
  TaskWindowUiStep(
    pattern: 'the chat shows {string} with the file {string}',
    handler: _checkSentFile,
  ),
  TaskWindowUiStep(
    pattern: 'the file {string} is too large to send',
    handler: _refuseLargeFile,
  ),
  TaskWindowUiStep(
    pattern: 'the message box says why {string} was not added',
    handler: _checkFileProblem,
  ),
];
