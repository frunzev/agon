import 'dart:math';

import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/project.dart';
import 'package:agent_orchestration/data/models/workspace.dart';
import 'package:agent_orchestration/icons/app_icon_kind.dart';
import 'package:agent_orchestration/presentation/identifier_text.dart';
import 'package:agent_orchestration/screens/projects.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/shell/app_section.dart';
import 'package:agent_orchestration/widgets/app_button.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/app_harness.dart';
import '../../support/random_inputs.dart';
import '../support/back_link_steps.dart';
import '../support/refused_action_properties.dart';
import 'project_screen_inputs.dart';

Future<ShownProjectPage?> _browseFilesOfRandomProject(
  WidgetTester tester,
  Random random,
) async {
  final ShownProjectPage page = await pumpRandomProjectPage(tester, random);
  if (page.project.repositories.isEmpty) {
    return null;
  }

  await tapButtonLabelled(tester, 'Browse files');
  return page;
}

ScopeCatalogParts _readCatalog(WidgetTester tester) {
  final ProjectRulesSection section = tester.widget(
    find.byType(ProjectRulesSection),
  );
  return (
    workspaces: section.catalog.workspaces,
    projects: section.catalog.projects,
  );
}

typedef ScopeCatalogParts = ({
  List<Workspace> workspaces,
  List<Project> projects,
});

void main() {
  testWidgets('test_open_files_property_row_tap_opens_that_repository', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1051101);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ShownProjectPage page = await pumpRandomProjectPage(
        tester,
        random,
      );
      if (page.project.repositories.isEmpty) {
        continue;
      }
      final int index = random.nextInt(page.project.repositories.length);
      final Repository repository = page.project.repositories[index];
      final Finder title = find.text(
        describeRepositoryPath(repository.address),
      );

      await tester.ensureVisible(title.first);
      await tester.tap(title.first);
      await pumpFrames(tester);

      final AppRoute route = page.navigation.currentRoute;
      expect(route, isA<ProjectFilesRoute>());
      expect(
        describeRepositoryPath((route as ProjectFilesRoute).repositoryAddress),
        describeRepositoryPath(repository.address),
      );
      expect(route.projectId, page.project.id);
    }
  });

  testWidgets('test_open_files_property_browse_files_opens_the_first', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1051102);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ShownProjectPage? page = await _browseFilesOfRandomProject(
        tester,
        random,
      );
      if (page == null) {
        continue;
      }

      expect(
        page.navigation.currentRoute,
        ProjectFilesRoute(
          projectId: page.project.id,
          repositoryAddress: page.project.repositories.first.address,
        ),
      );
    }
  });

  testWidgets('test_open_files_property_keeps_the_project_page_below', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1051103);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ShownProjectPage? page = await _browseFilesOfRandomProject(
        tester,
        random,
      );
      if (page == null) {
        continue;
      }

      expect(page.navigation.routes, hasLength(2));
      expect(page.navigation.routes.first, ProjectRoute(page.project.id));
    }
  });

  testWidgets('test_build_catalog_property_lists_every_workspace', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1051107);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ShownProjectPage page = await pumpRandomProjectPage(
        tester,
        random,
      );

      expect(
        _readCatalog(tester).workspaces,
        page.dependencies.workspaceRepository.listWorkspaces(),
      );
    }
  });

  testWidgets('test_build_catalog_property_lists_every_workspace_project', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1051108);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ShownProjectPage page = await pumpRandomProjectPage(
        tester,
        random,
      );
      final List<ProjectId> expected = <ProjectId>[
        for (final Workspace workspace
            in page.dependencies.workspaceRepository.listWorkspaces())
          for (final Project project
              in page.dependencies.projectRepository.listProjects(
                workspace.id,
              ))
            project.id,
      ];

      expect(
        _readCatalog(tester).projects.map((Project project) => project.id),
        expected,
      );
    }
  });

  testWidgets('test_build_catalog_property_shown_project_is_listed_once', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1051109);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ShownProjectPage page = await pumpRandomProjectPage(
        tester,
        random,
      );
      final List<Project> projects = _readCatalog(tester).projects;

      expect(
        projects.where((Project project) => project.id == page.project.id),
        hasLength(1),
      );
    }
  });

  testWidgets('test_project_screen_property_back_link_returns_to_projects', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1051110);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ShownProjectPage page = await pumpRandomProjectPage(
        tester,
        random,
      );

      await tapBackLink(tester);

      expect(page.navigation.routes, const <AppRoute>[
        SectionRoute(AppSection.projects),
      ]);
    }
  });

  testWidgets('test_project_screen_property_requirements_need_a_repository', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1051111);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ShownProjectPage page = await pumpRandomProjectPage(
        tester,
        random,
      );
      final ProjectId projectId = page.project.id;

      final AppButton requirementsButton = tester.widget<AppButton>(
        find.widgetWithText(AppButton, 'Requirements'),
      );
      expect(requirementsButton.icon, AppIconKind.requirements);

      await tapButtonLabelled(tester, 'Requirements');

      expect(page.navigation.routes, <AppRoute>[
        ProjectRoute(projectId),
        if (page.project.repositories.isNotEmpty)
          ProjectRequirementsRoute(projectId: projectId),
      ]);
    }
  });
}
