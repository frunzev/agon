import 'package:flutter/material.dart' hide DataTable;
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/data/models/workspace.dart';
import 'package:agent_orchestration/data/repository/workspace_repository.dart';
import 'package:agent_orchestration/screens/workflow_builder.dart';
import 'package:agent_orchestration/screens/workflows.dart';
import 'package:agent_orchestration/widgets/forms/form_field_block.dart';

import '../support/app_harness.dart';
import '../support/builder_harness.dart';
import '../support/form_finders.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';
import 'runners_ui_dependencies.dart';
import 'workflows_ui_dependencies.dart';
import 'workflows_ui_screens.dart';
import 'workflows_ui_world.dart';

const String _builderTask = 'Build the release.';
const String _runsOnLabel = 'Runs on';
const String _taskLabel = 'Task';
const String _builderWorkflowName = 'mobile-release';

Future<void> createInBuilder(
  WorkflowsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final WidgetTester tester = world.tester;
  final AppDependencies dependencies = buildWorkflowBuilderDependencies(
    runnerNames: world.pairedRunnerNames,
    workflows: const <Workflow>[],
  );
  world.builderDependencies = dependencies;
  await openScenarioSection(
    tester,
    route: workflowsSectionRoute,
    dependencies: dependencies,
  );

  await tapAndSettle(tester, findAppButton(newWorkflowTitle));
  await enterFieldText(
    tester,
    label: workflowNameLabel,
    text: convertLabelToName(captures.texts[0]),
  );
  await tapAndSettle(tester, findAppButton(addAgentLabel));
  await tapAndSettle(tester, find.byType(DropdownButton<AgentKindChoice>));
  await tapAndSettle(tester, find.text(AgentKind.claudeCode.label).last);
  await enterFieldText(tester, label: _taskLabel, text: _builderTask);
  await tapAndSettle(tester, findAppButton(signAndSaveLabel));
}

Future<void> checkListShowsInEveryWorkspace(
  WorkflowsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final String workflowName = convertLabelToName(captures.texts[0]);
  final WorkspaceRepository workspaces =
      world.builderDependencies.workspaceRepository;
  for (final Workspace workspace in workspaces.listWorkspaces()) {
    await workspaces.switchWorkspace(workspace.id);
    await pumpFrames(world.tester);

    final Finder shownName = find.descendant(
      of: find.byType(WorkflowsScreen),
      matching: find.text(workflowName),
    );
    expect(shownName, findsOneWidget, reason: workspace.name);
  }
}

Future<void> pairTwoRunners(
  WorkflowsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.pairRunner(captures.texts[0]);
  world.pairRunner(captures.texts[1]);
}

Future<void> openAgentInBuilder(
  WorkflowsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final String agentName = captures.texts[0];
  final Workflow workflow = buildScenarioWorkflow(
    workflowName: _builderWorkflowName,
    agents: <ScenarioAgent>[
      (agentName: agentName, runsOn: const AnyFreeRunner()),
    ],
  );
  await openScenarioSection(
    world.tester,
    route: workflowsSectionRoute,
    dependencies: buildWorkflowBuilderDependencies(
      runnerNames: world.pairedRunnerNames,
      workflows: <Workflow>[workflow],
    ),
  );

  await tapAndSettle(world.tester, find.text(_builderWorkflowName));
  await selectDiagramNode(world.tester, agentName);
  world.openedAgentName = agentName;
}

Finder _findRunsOnField() {
  return find.descendant(
    of: find.byWidgetPredicate(
      (Widget widget) =>
          widget is FormFieldBlock && widget.label == _runsOnLabel,
    ),
    matching: find.byType(DropdownButton<RunnerTarget>),
  );
}

RunnerTarget _readChosenTarget(WidgetTester tester, String agentName) {
  final AgentSettingsPanel panel = tester.widget<AgentSettingsPanel>(
    find.byType(AgentSettingsPanel),
  );
  expect(panel.agent.name, agentName);
  return panel.agent.runsOn;
}

Future<void> _chooseRunner(WorkflowsUiWorld world, String runnerName) async {
  final WidgetTester tester = world.tester;
  await tapAndSettle(tester, _findRunsOnField());
  final Finder offeredRunner = find.text(runnerName);
  expect(offeredRunner, findsWidgets, reason: runnerName);
  await tester.tap(offeredRunner.last);
  await pumpFrames(tester);

  final DeviceId runnerId = identifyScenarioRunnerDevice(runnerName);
  final RunnerTarget chosen = _readChosenTarget(tester, world.openedAgentName);
  expect(chosen, SpecificRunner(runnerId), reason: runnerName);
}

Future<void> checkRunnerChoices(
  WorkflowsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  for (final String runnerName in captures.texts) {
    await _chooseRunner(world, runnerName);
  }
}
