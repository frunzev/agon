import 'dart:convert';

import 'package:agent_orchestration/features/agents/talk_with_agon/agon_chat_view.dart';
import 'package:agent_orchestration/shared/agon/agon_item.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/agon_item_arguments.dart';
import '../support/app_harness.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'gherkin/step_pattern.dart';
import 'main_agent_talk_steps.dart';
import 'main_agent_ui_world.dart';

typedef MainAgentStepHandler = StepHandler<MainAgentUiWorld>;

MainAgentStepHandler openSavedItem(AgonItemKind kind) {
  return (
    MainAgentUiWorld world,
    StepCaptures captures,
    DataTable table,
  ) async {
    await world.openItem(await world.saveItem(kind, captures.texts.single));
  };
}

MainAgentStepHandler checkAgonReadsOpenItem(AgonItemKind kind) {
  return (
    MainAgentUiWorld world,
    StepCaptures captures,
    DataTable table,
  ) async {
    final String title = captures.texts.single;
    final String shownItem = jsonEncode(<String, Object?>{
      'kind': kind.wireName,
      'id': world.findItem(title).id,
      'title': nameAgonItem(kind, title),
    });

    expect(world.agon.receivedMessages.last, contains(shownItem));
  };
}

Future<void> writeWithTaskOpen(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final AgonItem task = await world.saveItem(
    AgonItemKind.task,
    captures.texts.single,
  );
  await world.openItem(task);
  await world.writeToAgon('explain this');
  await world.letAgonFinish();
}

Future<void> openWorkflowAndWriteAgain(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final AgonItem workflow = await world.saveItem(
    AgonItemKind.workflow,
    captures.texts.single,
  );
  await world.openItem(workflow);
  await world.writeToAgon('and this');
  await world.letAgonFinish();
}

Future<void> checkOnlyUserWordsShow(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(findInAgonChat(captures.texts.single), findsOneWidget);
  expect(
    find.descendant(
      of: find.byType(AgonChatView),
      matching: find.textContaining('Fix login'),
    ),
    findsNothing,
  );
  await pumpFrames(world.tester);
}
