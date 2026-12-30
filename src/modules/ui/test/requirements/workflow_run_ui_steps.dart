import 'package:agent_orchestration/features/tasks/run_task/run_message_box.dart';
import 'package:agent_orchestration/shared/chat/chat_composer.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/message_box_menus.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';
import 'workflows_ui_dependencies.dart';
import 'workflows_ui_screens.dart';
import 'workflows_ui_world.dart';

Future<void> placeTwoAgents(
  WorkflowsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.placeAgent(
    agentName: captures.texts[0],
    runnerName: captures.texts[1],
  );
  world.placeAgent(
    agentName: captures.texts[2],
    runnerName: captures.texts[3],
  );
}

Future<void> openRun(
  WorkflowsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final String taskTitle = captures.texts[0];
  final Workflow workflow = buildScenarioWorkflow(
    workflowName: convertLabelToName(taskTitle),
    agents: <ScenarioAgent>[
      for (final PlacedAgent placed in world.placedAgents)
        placeOnItsRunner(placed),
    ],
  );
  await openScenarioSection(
    world.tester,
    route: const SectionRoute(AppSection.tasks),
    dependencies: buildRunningWorkflowDependencies(
      taskTitle: taskTitle,
      workflow: workflow,
      agents: world.placedAgents,
    ),
  );

  await tapAndSettle(world.tester, find.text(taskTitle).first);
}

Future<void> checkStepRunners(
  WorkflowsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await openBoxMenu(
    world.tester,
    box: find.byType(ChatComposer),
    menuLabel: stepMenuLabel,
  );

  for (final int pairStart in <int>[0, 2]) {
    final String stepName = captures.texts[pairStart];
    final String runnerName = captures.texts[pairStart + 1];
    final Finder shownRunner = find.descendant(
      of: findMenuOption(stepName),
      matching: find.textContaining(runnerName, findRichText: true),
    );
    expect(shownRunner, findsWidgets, reason: '$stepName on $runnerName');
  }
}
