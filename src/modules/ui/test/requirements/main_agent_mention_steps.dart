import 'package:agent_orchestration/features/agents/talk_with_agon/agon_frame.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_message_box.dart';
import 'package:agent_orchestration/features/tasks/run_task/run_message_box.dart';
import 'package:agent_orchestration/features/tasks/run_task/task_run_screen.dart';
import 'package:agent_orchestration/shared/agon/agon_item.dart';
import 'package:agent_orchestration/shared/chat/suggestion_list.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/product_name.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/agon_item_arguments.dart';
import '../support/app_harness.dart';
import '../support/chat_composer_harness.dart';
import '../support/message_box_menus.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';
import 'main_agent_page_steps.dart';
import 'main_agent_ui_world.dart';

final Finder _agonField = find.descendant(
  of: find.byType(AgonMessageBox),
  matching: findComposerField(),
);

MainAgentStepHandler _saveItem(AgonItemKind kind) {
  return (
    MainAgentUiWorld world,
    StepCaptures captures,
    DataTable table,
  ) async {
    await world.saveItem(kind, captures.texts.single);
  };
}

Future<void> _typeToAgon(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openAppIfClosed();
  await world.tester.enterText(_agonField, captures.texts.single);
  await pumpFrames(world.tester);
}

Future<void> _pickOfferedName(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final Finder offer = find.descendant(
    of: find.byType(SuggestionList),
    matching: find.text(captures.texts.single),
  );
  await world.tester.ensureVisible(offer);
  await world.tester.tap(offer);
  await pumpFrames(world.tester);
}

void _expectOffered(String name) {
  expect(
    find.descendant(
      of: find.byType(SuggestionList),
      matching: find.text(name, skipOffstage: false),
    ),
    findsWidgets,
    reason: name,
  );
}

MainAgentStepHandler _checkOffersItem(AgonItemKind kind) {
  return (
    MainAgentUiWorld world,
    StepCaptures captures,
    DataTable table,
  ) async {
    _expectOffered(nameAgonItem(kind, captures.texts.single));
  };
}

Future<void> _checkOffersRunners(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final List<Runner> runners = world.dependencies.runnerRepository
      .listRunners();
  expect(runners, isNotEmpty);
  for (final Runner runner in runners) {
    _expectOffered(
      world.dependencies.deviceRepository.findDevice(runner.deviceId).name,
    );
  }
}

Future<void> _checkBoxHolds(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final EditableText input = world.tester.widget(
    find.descendant(of: _agonField, matching: find.byType(EditableText)),
  );
  expect(input.controller.text, captures.texts.single);
}

Future<void> _checkNothingSent(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.agon.receivedMessages, isEmpty);
}

Future<void> _chooseAgonInTask(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await chooseInBox(
    world.tester,
    box: find.byType(RunMessageBox),
    menuLabel: stepMenuLabel,
    optionLabel: productName,
  );
}

Future<void> _checkAgonOverTask(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final Rect task = world.tester.getRect(find.byType(TaskRunScreen));
  final Rect chat = world.tester.getRect(find.byType(AgonFrame));
  expect(task.contains(chat.center), isTrue);
}

Future<void> _checkTaskStaysOpen(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(find.byType(TaskRunScreen), findsOneWidget);
}

List<MainAgentUiStep> listMainAgentMentionSteps() {
  return <MainAgentUiStep>[
    for (final AgonItemKind kind in AgonItemKind.values) ...<MainAgentUiStep>[
      MainAgentUiStep(
        pattern: 'the ${kind.wireName} {string} exists',
        handler: _saveItem(kind),
      ),
      MainAgentUiStep(
        pattern: 'the message box offers the ${kind.wireName} {string}',
        handler: _checkOffersItem(kind),
      ),
    ],
    const MainAgentUiStep(
      pattern: 'the user types {string} to Agon',
      handler: _typeToAgon,
    ),
    const MainAgentUiStep(
      pattern: 'the user picks {string} from the offered names',
      handler: _pickOfferedName,
    ),
    const MainAgentUiStep(
      pattern: 'the message box offers every runner of the workspace',
      handler: _checkOffersRunners,
    ),
    const MainAgentUiStep(
      pattern: 'the message box to Agon holds {string}',
      handler: _checkBoxHolds,
    ),
    const MainAgentUiStep(
      pattern: 'nothing is sent to Agon',
      handler: _checkNothingSent,
    ),
    const MainAgentUiStep(
      pattern: 'the user chooses Agon in its message box',
      handler: _chooseAgonInTask,
    ),
    const MainAgentUiStep(
      pattern: 'the chat with Agon shows over the task',
      handler: _checkAgonOverTask,
    ),
    const MainAgentUiStep(
      pattern: 'the task stays open',
      handler: _checkTaskStaysOpen,
    ),
  ];
}
