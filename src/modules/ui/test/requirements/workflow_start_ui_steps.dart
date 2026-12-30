import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import '../support/fake_task_work_links.dart';
import '../support/message_box_menus.dart';
import '../support/random_scope_catalogs.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';
import 'workflow_page_ui_steps.dart';
import 'workflows_ui_steps.dart';
import 'workflows_ui_world.dart';

const List<WorkflowsUiStep> workflowStartSteps = <WorkflowsUiStep>[
  WorkflowsUiStep(
    pattern: 'the projects {string} and {string} exist',
    handler: _keepOnlyProjects,
  ),
  WorkflowsUiStep(
    pattern: 'only the project {string} exists',
    handler: _keepOnlyProjects,
  ),
  WorkflowsUiStep(
    pattern: 'the page offers the projects {string} and {string}',
    handler: _checkOfferedProjects,
  ),
  WorkflowsUiStep(
    pattern: 'the user picks the project {string}',
    handler: _pickProject,
  ),
  WorkflowsUiStep(
    pattern: 'no task runs the workflow {string}',
    handler: _checkNothingRuns,
  ),
  WorkflowsUiStep(
    pattern: 'the workflow {string} runs only in the project {string}',
    handler: _checkRunsOnlyIn,
  ),
];

Future<void> _keepOnlyProjects(
  WorkflowsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final AppDependencies base = buildDependenciesWithoutTasks();
  final WorkspaceId workspaceId = base.workspaceRepository
      .currentWorkspace()
      .id;
  final List<Project> projects = <Project>[
    for (final String name in captures.texts)
      buildNamedProject(
        projectId: ProjectId('project-$name'),
        workspaceId: workspaceId,
        name: name,
      ),
  ];
  world.app.replaceDependencies(
    replaceRepositories(
      base,
      projectRepository: buildProjectRepositoryOver(base, projects),
    ),
  );
}

Future<void> _checkOfferedProjects(
  WorkflowsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(listMenuOptions(world.tester), captures.texts);
}

Future<void> _pickProject(
  WorkflowsUiWorld world,
  StepCaptures captures,
  DataTable table,
) => chooseMenuOption(world.tester, captures.texts.single);

Future<void> _checkNothingRuns(
  WorkflowsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(listProjectsRunning(world, captures.texts.single), isEmpty);
}

Future<void> _checkRunsOnlyIn(
  WorkflowsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String workflowName, String projectName] = captures.texts;
  expect(listProjectsRunning(world, workflowName), <String>[projectName]);
}
