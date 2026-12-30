import 'package:agent_orchestration/features/agents/talk_with_agon/agon_message_box.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_session.dart';
import 'package:agent_orchestration/shared/agon/agon_item.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import '../support/fakes.dart';
import '../support/hosted_windows.dart';
import '../support/scripted_agon.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';
import 'main_agent_restart_ui_steps.dart';
import 'main_agent_ui_world.dart';
import 'main_agent_work_steps.dart';

const List<String> _messages = <String>['fix the login', 'and test it'];

const List<MainAgentUiStep> mainAgentOnceSteps = <MainAgentUiStep>[
  MainAgentUiStep(
    pattern: 'the user wrote to Agon in two windows while Agon was working',
    handler: _writeInTwoWindows,
  ),
  MainAgentUiStep(
    pattern: 'the user wrote to Agon on two devices while Agon was working',
    handler: _writeOnTwoDevices,
  ),
  MainAgentUiStep(
    pattern: 'Agon answers with the new task {string}',
    handler: _answerWithNewTask,
  ),
  MainAgentUiStep(
    pattern: 'the task {string} is saved once',
    handler: _checkSavedOnce,
  ),
  MainAgentUiStep(
    pattern:
        'Agon answered with the new task {string} and the app still writes it',
    handler: writeTitle,
  ),
  MainAgentUiStep(
    pattern:
        'the user writes again and Agon answers with the new task {string}',
    handler: _writeAgainForNewTask,
  ),
];

Future<void> _writeInTwoWindows(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final HostedWindows hosted = await pumpWindowsOver(
    world.tester,
    world.dependencies,
  );
  hosted.windowList.openSectionWindow();
  await pumpFrames(world.tester);
  await closeShownNotices(world.tester);

  for (int window = 0; window < _messages.length; window += 1) {
    world.agon.keepWorking();
    await world.writeInFrame(
      find.byType(AgonMessageBox).at(window),
      _messages[window],
    );
    await pumpFrames(world.tester);
  }
}

Future<void> _writeOnTwoDevices(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.agon.keepWorking();
  await world.writeToAgon(_messages.first);
  await pumpFrames(world.tester);

  final AgonSession phoneSession = AgonSession(
    dependencies: world.dependencies,
  );
  final AppNavigation phoneNavigation = AppNavigation(
    initialRoute: const SectionRoute(AppSection.tasks),
  );
  world.agon.keepWorking();
  await phoneSession.sendUserMessage(
    _messages.last,
    navigation: phoneNavigation,
  );
}

Future<void> _answerWithNewTask(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final FakeAgonRepository chat =
      world.dependencies.agonRepository as FakeAgonRepository;
  chat.answerNow(
    writeAgonReply('Doing it now.', <JsonObject>[
      buildCreatingAction(world, AgonItemKind.task, captures.texts.single),
    ]),
  );
  await world.letAgonFinish();
}

Future<void> _writeAgainForNewTask(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final String title = captures.texts.single;
  world.answerWithActions(<JsonObject>[
    buildCreatingAction(world, AgonItemKind.task, title),
  ]);
  await world.writeToAgon(_messages.last);
  await waitForTask(world, title);
  await world.letAgonFinish();
}

Future<void> _checkSavedOnce(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final Iterable<Task> saved = world.dependencies.taskRepository
      .listTasks()
      .where((Task task) => task.title == captures.texts.single);
  expect(saved, hasLength(1));
}
