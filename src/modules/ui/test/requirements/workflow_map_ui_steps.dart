import 'dart:convert';

import 'package:agent_orchestration/features/workflows/design_workflow/agent_node_box.dart';
import 'package:agent_orchestration/features/workflows/design_workflow/read_only_workflow_diagram.dart';
import 'package:agent_orchestration/shared/chat/work_fold.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/models/scope.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/widgets/code_block.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/builder_harness.dart';
import '../support/form_finders.dart';
import '../support/gallery/gallery_workflow_agents.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'gherkin/step_pattern.dart';
import 'page_ui_steps.dart';
import 'workflow_page_ui_steps.dart';
import 'workflows_ui_dependencies.dart';
import 'workflows_ui_world.dart';

const double _columnDistance = 168;

const List<StepDefinition<WorkflowsUiWorld>> workflowMapSteps =
    <StepDefinition<WorkflowsUiWorld>>[
      StepDefinition<WorkflowsUiWorld>(
        pattern: 'nobody has signed the workflow {string} yet',
        handler: _checkNeverSigned,
      ),
      StepDefinition<WorkflowsUiWorld>(
        pattern:
            'the step {string} of the workflow {string} is worked on by '
            '{string}',
        handler: _checkWorker,
      ),
      StepDefinition<WorkflowsUiWorld>(
        pattern: 'the user picks the step {string}',
        handler: _pickStep,
      ),
      StepDefinition<WorkflowsUiWorld>(
        pattern: 'the page shows {string} under {string}',
        handler: _checkSetting,
      ),
      StepDefinition<WorkflowsUiWorld>(
        pattern: 'the user unfolds {string}',
        handler: _unfold,
      ),
      StepDefinition<WorkflowsUiWorld>(
        pattern: 'the page shows the signed source of {string}',
        handler: _checkSource,
      ),
      StepDefinition<WorkflowsUiWorld>(
        pattern:
            'the user sees the workflow {string} with {int} steps side by '
            'side',
        handler: _openStepsSideBySide,
      ),
      StepDefinition<WorkflowsUiWorld>(
        pattern: 'the steps are drawn smaller than before',
        handler: _checkSmaller,
      ),
      StepDefinition<WorkflowsUiWorld>(
        pattern: 'the steps are drawn larger than before',
        handler: _checkLarger,
      ),
      StepDefinition<WorkflowsUiWorld>(
        pattern: 'the user sees all {int} steps at once',
        handler: _checkAllStepsSeen,
      ),
    ];

Future<void> _checkNeverSigned(
  WorkflowsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(readSignedDocument(world, captures.texts.single), isNull);
}

Future<void> _checkWorker(
  WorkflowsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String stepName, String workflowName, String agentLabel] =
      captures.texts;
  final Workflow workflow = findNamedWorkflow(
    world.app.dependencies,
    workflowName,
  );
  final WorkflowAgent step = workflow.agents.singleWhere(
    (WorkflowAgent step) => step.name == stepName,
  );

  expect(step.kind?.label, agentLabel);
}

Future<void> _pickStep(
  WorkflowsUiWorld world,
  StepCaptures captures,
  DataTable table,
) => pressOn(world.tester, findDiagramNode(captures.texts.single));

Future<void> _checkSetting(
  WorkflowsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String choice, String setting] = captures.texts;
  expect(findFieldText(setting, choice), findsOneWidget);
}

Future<void> _unfold(
  WorkflowsUiWorld world,
  StepCaptures captures,
  DataTable table,
) => pressFold(world.tester, captures.texts.single);

Future<void> pressFold(WidgetTester tester, String title) {
  final Finder shownTitle = find.descendant(
    of: find.byType(WorkFold),
    matching: find.textContaining(title),
  );
  return pressOn(tester, shownTitle);
}

Future<void> _checkSource(
  WorkflowsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final String signedSource = readSignedDocument(
    world,
    captures.texts.single,
  )!;
  final Finder lines = find.descendant(
    of: find.byType(CodeBlock),
    matching: find.byType(Text),
  );
  final List<String?> shownLines = <String?>[
    for (final Text line in world.tester.widgetList<Text>(lines)) line.data,
  ];

  expect(shownLines, const LineSplitter().convert(signedSource));
}

Future<void> _openStepsSideBySide(
  WorkflowsUiWorld world,
  StepCaptures captures,
  DataTable table,
) => openStepsSideBySide(
  world,
  workflowName: captures.texts.single,
  stepCount: captures.numbers.single,
);

Future<void> _checkSmaller(
  WorkflowsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(measureStepWidth(world), lessThan(world.stepWidthAtFirst));
}

Future<void> _checkLarger(
  WorkflowsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(measureStepWidth(world), greaterThan(world.stepWidthAtFirst));
}

Future<void> _checkAllStepsSeen(
  WorkflowsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(countSeenSteps(world), captures.numbers.single);
}

Future<void> openStepsSideBySide(
  WorkflowsUiWorld world, {
  required String workflowName,
  required int stepCount,
}) async {
  final Workflow workflow = Workflow(
    id: WorkflowId('workflow-$workflowName'),
    name: workflowName,
    availability: const AllWorkspaces(),
    agents: <WorkflowAgent>[
      for (int column = 0; column < stepCount; column += 1)
        buildGalleryAgent(
          workflowName: workflowName,
          name: 'step-$column',
          kind: AgentKind.claudeCode,
          runsOn: const AnyFreeRunner(),
          position: CanvasPosition(
            horizontal: column * _columnDistance,
            vertical: 0,
          ),
        ),
    ],
    connections: const <AgentConnection>[],
    signature: null,
  );
  world.app.replaceDependencies(
    buildWorkflowBuilderDependencies(
      runnerNames: const <String>[],
      workflows: <Workflow>[workflow],
    ),
  );

  await world.app.openApp(WorkflowDetailRoute(workflow.id));
  world.stepWidthAtFirst = measureStepWidth(world);
}

double measureStepWidth(WorkflowsUiWorld world) {
  return world.tester.getRect(find.byType(AgentNodeBox).first).width;
}

int countSeenSteps(WorkflowsUiWorld world) {
  final WidgetTester tester = world.tester;
  final Rect map = tester.getRect(find.byType(ReadOnlyWorkflowDiagram));
  final Finder steps = find.byType(AgentNodeBox);
  final int stepCount = steps.evaluate().length;

  int seenSteps = 0;
  for (int i = 0; i < stepCount; i += 1) {
    final Rect step = tester.getRect(steps.at(i));
    if (map.expandToInclude(step) == map) {
      seenSteps += 1;
    }
  }
  return seenSteps;
}
