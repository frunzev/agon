import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/data/rules/run_lifecycle.dart';
import 'package:flutter_test/flutter_test.dart';

import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'gherkin/step_pattern.dart';
import 'page_ui_steps.dart';
import 'tasks_page_ui_steps.dart';
import 'workflows_ui_world.dart';

const List<StepDefinition<WorkflowsUiWorld>> workflowPageSteps =
    <StepDefinition<WorkflowsUiWorld>>[
      StepDefinition<WorkflowsUiWorld>(
        pattern: 'the workflow {string} has a change nobody signed',
        handler: _rememberChange,
      ),
      StepDefinition<WorkflowsUiWorld>(
        pattern: 'the workflow {string} is signed',
        handler: _checkSigned,
      ),
      StepDefinition<WorkflowsUiWorld>(
        pattern: 'the changed version of {string} runs from now on',
        handler: _checkChangeRuns,
      ),
      StepDefinition<WorkflowsUiWorld>(
        pattern: 'the last signed version of {string} stays',
        handler: _checkSignedVersionStays,
      ),
      StepDefinition<WorkflowsUiWorld>(
        pattern: 'the user picks {string} under {string}',
        handler: pickSettingOnPage,
      ),
      StepDefinition<WorkflowsUiWorld>(
        pattern: 'the workflow {string} waits for a signature',
        handler: _checkWaitsForSignature,
      ),
      StepDefinition<WorkflowsUiWorld>(
        pattern: 'a task runs the workflow {string}',
        handler: _checkTaskRuns,
      ),
      StepDefinition<WorkflowsUiWorld>(
        pattern: 'the task {string} ran the workflow {string}',
        handler: _checkTaskRan,
      ),
      StepDefinition<WorkflowsUiWorld>(
        pattern: 'the user deletes the workflow {string}',
        handler: _deleteWorkflow,
      ),
    ];

Future<void> _rememberChange(
  WorkflowsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final WorkflowChange? change = _findChange(world, captures.texts.single);
  expect(change, isNotNull);
  world.unsignedChange = change!;
}

Future<void> _checkSigned(
  WorkflowsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(_findChange(world, captures.texts.single), isNull);
  expect(readSignedDocument(world, captures.texts.single), isNotNull);
}

Future<void> _checkChangeRuns(
  WorkflowsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(_findChange(world, captures.texts.single), isNull);
  expect(
    readSignedDocument(world, captures.texts.single),
    world.unsignedChange.changedDocument,
  );
}

Future<void> _checkSignedVersionStays(
  WorkflowsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(_findChange(world, captures.texts.single), isNull);
  expect(
    readSignedDocument(world, captures.texts.single),
    world.unsignedChange.signedDocument,
  );
}

Future<void> _checkWaitsForSignature(
  WorkflowsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(_findChange(world, captures.texts.single), isNotNull);
}

Future<void> _checkTaskRuns(
  WorkflowsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(listProjectsRunning(world, captures.texts.single), hasLength(1));
}

Future<void> _checkTaskRan(
  WorkflowsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String title, String workflowName] = captures.texts;
  final AppDependencies dependencies = world.app.dependencies;
  final Task task = findNamedTask(dependencies, title);
  final Workflow workflow = findNamedWorkflow(dependencies, workflowName);

  expect(task.doer, WorkflowDoer(workflow.id));
  expect(dependencies.taskRepository.listRuns(task.id), isNotEmpty);
}

Future<void> _deleteWorkflow(
  WorkflowsUiWorld world,
  StepCaptures captures,
  DataTable table,
) {
  final AppDependencies dependencies = world.app.dependencies;
  final Workflow workflow = findNamedWorkflow(
    dependencies,
    captures.texts.single,
  );
  return dependencies.workflowRepository.deleteWorkflow(workflow.id);
}

WorkflowChange? _findChange(WorkflowsUiWorld world, String name) {
  final AppDependencies dependencies = world.app.dependencies;
  return dependencies.workflowRepository.findPendingChange(
    findNamedWorkflow(dependencies, name).id,
  );
}

String? readSignedDocument(WorkflowsUiWorld world, String name) {
  return findNamedWorkflow(
    world.app.dependencies,
    name,
  ).signature?.signedDocument;
}

List<String> listProjectsRunning(WorkflowsUiWorld world, String workflow) {
  final AppDependencies dependencies = world.app.dependencies;
  final WorkflowDoer doer = WorkflowDoer(
    findNamedWorkflow(dependencies, workflow).id,
  );
  return <String>[
    for (final Task task in dependencies.taskRepository.listTasks())
      if (task.doer == doer)
        for (final Run run in dependencies.taskRepository.listRuns(task.id))
          if (isRunActive(run))
            dependencies.projectRepository.findProject(task.projectId).name,
  ];
}
