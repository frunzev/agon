import 'package:agent_orchestration/features/tasks/run_task/changed_files_panel.dart';
import 'package:agent_orchestration/features/tasks/run_task/run_page_header.dart';
import 'package:agent_orchestration/features/tasks/run_task/task_file_panel.dart';
import 'package:agent_orchestration/shared/chat/chat_picture.dart';
import 'package:agent_orchestration/shared/chat/picture_window.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/attached_file.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/rules/attached_files.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/widgets/code_snippet.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/attached_file_samples.dart';
import '../support/picture_samples.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'gherkin/step_pattern.dart';
import 'page_ui_steps.dart';
import 'pages_ui_steps.dart';

const String _messageText = 'look at this';

const List<StepDefinition<PagesUiWorld>> pagesChatSteps =
    <StepDefinition<PagesUiWorld>>[
      StepDefinition<PagesUiWorld>(
        pattern: 'the user opens the changed file {string}',
        handler: _openChangedFile,
      ),
      StepDefinition<PagesUiWorld>(
        pattern: 'the chat of {string} shows the screenshot {string}',
        handler: _showScreenshot,
      ),
      StepDefinition<PagesUiWorld>(
        pattern: 'the user opens the screenshot in full size',
        handler: _openScreenshot,
      ),
    ];

Finder _findInChanges(Finder wanted) {
  return find.descendant(of: find.byType(ChangedFilesPanel), matching: wanted);
}

Future<void> _openChangedFile(
  PagesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final WidgetTester tester = world.app.tester;
  final Finder fileName = find.text(captures.texts.single);
  world.rememberTexts();

  await pressOn(tester, findPressable(changedFilesLabel));
  await pressOn(tester, _findInChanges(fileName));
  await pressOn(
    tester,
    find.descendant(
      of: _findInChanges(find.byType(CodeSnippet)),
      matching: fileName,
    ),
  );

  expect(find.byType(TaskFilePanel), findsOneWidget);
}

Future<void> _showScreenshot(
  PagesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String title, String fileName] = captures.texts;
  final AppDependencies dependencies = world.app.dependencies;
  final Task task = findNamedTask(dependencies, title);
  final Run run = dependencies.taskRepository.listRuns(task.id).single;
  final String message = writeAttachedFiles(
    text: _messageText,
    files: <AttachedFile>[
      AttachedFile(id: buildAttachedFileId(1), name: fileName),
    ],
  );

  await dependencies.chatRepository.sendMessage(run.id, message);
  await world.app.openApp(TaskRunRoute(run.id));
  await decodePictures(world.app.tester);
}

Future<void> _openScreenshot(
  PagesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final WidgetTester tester = world.app.tester;
  final Finder screenshot = find.descendant(
    of: find.byType(ChatPicture),
    matching: find.byType(RawImage),
  );
  await tester.ensureVisible(screenshot);
  await tester.pump();
  world.rememberTexts();

  await pressOn(tester, screenshot);

  expect(find.byType(PictureWindow), findsOneWidget);
}
