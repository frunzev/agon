import 'package:agent_orchestration/features/agents/talk_with_agon/agon_work_screen.dart';
import 'package:agent_orchestration/features/workflows/design_workflow/diagram_nodes.dart';
import 'package:agent_orchestration/shared/agon/agon_item.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/agon_item_arguments.dart';
import '../support/builder_harness.dart';
import '../support/fakes.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';
import 'main_agent_ui_world.dart';

const AppRoute _newWorkflowPage = AgonWorkRoute(AppSection.workflows);

JsonObject draftWorkflow(List<String> stepNames) {
  final List<String> stepIds = <String>[
    for (int i = 0; i < stepNames.length; i += 1) 'step-$i',
  ];
  return <String, Object?>{
    'command': 'draft_workflow',
    'name': null,
    'agents': <JsonObject>[
      for (int i = 0; i < stepNames.length; i += 1)
        buildAgonStep(id: stepIds[i], name: stepNames[i]),
    ],
    'connections': <JsonObject>[
      for (int i = 1; i < stepNames.length; i += 1)
        <String, Object?>{
          'from': stepIds[i - 1],
          'to': stepIds[i],
          'condition': null,
          'round_limit': null,
        },
    ],
  };
}

Future<void> _talkUntilDrafted(
  MainAgentUiWorld world, {
  required String message,
  required List<String> stepNames,
}) async {
  world.answerWithActions(<JsonObject>[draftWorkflow(stepNames)]);
  await world.writeToAgon(message);
  await world.letAgonFinish();
}

Future<void> openNewWorkflow(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await _talkUntilDrafted(
    world,
    message: 'make a workflow',
    stepNames: const <String>[],
  );
  expect(world.navigation.currentRoute, _newWorkflowPage);
}

Future<void> addTwoSteps(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.answerWithActions(<JsonObject>[draftWorkflow(captures.texts)]);
  await world.writeToAgon('add the steps');
}

Future<void> checkStepsAppearInOrder(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final String first = captures.texts[0];
  final String second = captures.texts[1];
  await world.pumpUntil(
    () => findDiagramNode(first).evaluate().isNotEmpty,
    awaited: 'the step $first',
  );
  expect(findDiagramNode(second), findsNothing);

  await world.pumpUntil(
    () => findDiagramNode(second).evaluate().isNotEmpty,
    awaited: 'the step $second',
  );
  expect(findDiagramNode(first), findsOneWidget);
  await world.letAgonFinish();
}

Finder _findMark() => find.text(addingStepText);

Finder _findMarkOn(String stepName) {
  return find.descendant(of: findDiagramNode(stepName), matching: _findMark());
}

Future<void> checkStepsMarkedInOrder(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  for (final String stepName in captures.texts) {
    await world.pumpUntil(
      () => _findMarkOn(stepName).evaluate().isNotEmpty,
      awaited: 'the mark on the step $stepName',
    );
    expect(_findMark(), findsOneWidget);
  }
}

Future<void> checkNoStepMarkedAtTheEnd(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.letAgonFinish();
  expect(_findMark(), findsNothing);
}

Future<void> tellAgonToBuild(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.answerWithActions(<JsonObject>[draftWorkflow(const <String>[])]);
  await world.writeToAgon(captures.texts.single);
  await world.letAgonFinish();
}

Future<void> checkEmptyWorkflowPage(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.navigation.currentRoute, _newWorkflowPage);
  expect(_newWorkflowPage.section.label, captures.texts.single);
  expect(find.byType(AgonWorkScreen), findsOneWidget);
  expect(find.textContaining('New workflow'), findsWidgets);
}

Future<void> addStepsWhileTalking(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await _talkUntilDrafted(
    world,
    message: 'first a step',
    stepNames: <String>[captures.texts[0]],
  );
  expect(world.navigation.currentRoute, _newWorkflowPage);
  expect(findDiagramNode(captures.texts[0]), findsOneWidget);
  expect(findDiagramNode(captures.texts[1]), findsNothing);
  await _talkUntilDrafted(
    world,
    message: 'then another step',
    stepNames: captures.texts,
  );
}

Future<void> checkPageShowsSteps(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.navigation.currentRoute, _newWorkflowPage);
  expect(findDiagramNode(captures.texts[0]), findsOneWidget);
  expect(findDiagramNode(captures.texts[1]), findsOneWidget);
}

Future<void> checkWorkflowSavedOnlyAtTheEnd(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final int savedBefore = world.dependencies.workflowRepository
      .listWorkflows()
      .length;
  expect(
    savedBefore,
    buildGalleryDependencies().workflowRepository.listWorkflows().length,
  );

  final JsonObject finished = <String, Object?>{
    ...buildAgonItemArguments(
      kind: AgonItemKind.workflow,
      title: 'Ship it',
      dependencies: world.dependencies,
    ),
    'command': 'create_workflow',
  };
  world.answerWithActions(<JsonObject>[finished]);
  await world.writeToAgon('save it');
  await world.letAgonFinish();
  expect(
    world.dependencies.workflowRepository.listWorkflows(),
    hasLength(savedBefore + 1),
  );
}
