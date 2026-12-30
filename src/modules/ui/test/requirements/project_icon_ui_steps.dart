import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/widgets/app_icon_button.dart';
import 'package:flutter_test/flutter_test.dart';

import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'gherkin/step_pattern.dart';
import 'page_ui_steps.dart';
import 'projects_ui_world.dart';

const List<StepDefinition<ProjectsUiWorld>> projectIconSteps =
    <StepDefinition<ProjectsUiWorld>>[
      StepDefinition<ProjectsUiWorld>(
        pattern: 'the page shows {string} only as an icon',
        handler: _checkIconOnly,
      ),
      StepDefinition<ProjectsUiWorld>(
        pattern: 'the user presses the icon {string}',
        handler: _pressIcon,
      ),
      StepDefinition<ProjectsUiWorld>(
        pattern: 'the app opens the files of the project {string}',
        handler: _checkFilesOpen,
      ),
      StepDefinition<ProjectsUiWorld>(
        pattern: 'the app opens the requirements of the project {string}',
        handler: _checkRequirementsOpen,
      ),
    ];

Future<void> _checkIconOnly(
  ProjectsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async => expectIconOnly(world, captures.texts.single);

void expectIconOnly(ProjectsUiWorld world, String name) {
  expect(world.tester.widget(findPressable(name)), isA<AppIconButton>());
  expect(find.text(name), findsNothing);
}

Future<void> _pressIcon(
  ProjectsUiWorld world,
  StepCaptures captures,
  DataTable table,
) => pressOn(world.tester, findPressable(captures.texts.single));

Future<void> _checkFilesOpen(
  ProjectsUiWorld world,
  StepCaptures captures,
  DataTable table,
) => expectFilesOpen(world, captures.texts.single);

Future<void> expectFilesOpen(ProjectsUiWorld world, String name) async {
  final Project project = await world.findProject(name);
  expect(
    world.app.navigation.currentRoute,
    ProjectFilesRoute(
      projectId: project.id,
      repositoryAddress: project.repositories.first.address,
    ),
  );
}

Future<void> _checkRequirementsOpen(
  ProjectsUiWorld world,
  StepCaptures captures,
  DataTable table,
) => expectRequirementsOpen(world, captures.texts.single);

Future<void> expectRequirementsOpen(ProjectsUiWorld world, String name) async {
  final Project project = await world.findProject(name);
  expect(
    world.app.navigation.currentRoute,
    ProjectRequirementsRoute(projectId: project.id),
  );
}
