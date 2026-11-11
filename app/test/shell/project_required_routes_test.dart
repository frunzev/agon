import 'dart:math';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/gallery/gallery_identifiers.dart';
import 'package:agent_orchestration/data/models/project.dart';
import 'package:agent_orchestration/data/rules/local_folder_address.dart';
import 'package:agent_orchestration/screens/jobs/job_form_screen.dart';
import 'package:agent_orchestration/screens/new_items/new_item_screen.dart';
import 'package:agent_orchestration/screens/projects/first_project_name.dart';
import 'package:agent_orchestration/screens/projects/new_project_screen.dart';
import 'package:agent_orchestration/screens/tasks/task_form_screen.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/shell/app_section.dart';
import 'package:agent_orchestration/shell/route_screens.dart';

import '../support/app_harness.dart';
import '../support/fake_task_work_links.dart';
import '../support/fixed_folder_picker.dart';
import '../support/form_finders.dart';
import '../support/random_inputs.dart';
import '../support/widget_harness.dart';

const int _largestRebuildCount = 4;

final Map<AppRoute, Type> _newWorkScreens = <AppRoute, Type>{
  const NewTaskRoute(): TaskFormScreen,
  const NewJobRoute(): JobFormScreen,
  const NewWorkflowTaskRoute(GalleryWorkflowIds.release): TaskFormScreen,
  const NewWorkflowTaskRoute(GalleryWorkflowIds.nightlyTests): TaskFormScreen,
  ItemDraftingRoute(const NewTaskRoute()): NewItemScreen,
  ItemDraftingRoute(const NewJobRoute()): NewItemScreen,
  ItemDraftingRoute(const NewWorkflowTaskRoute(GalleryWorkflowIds.release)):
      NewItemScreen,
};

AppDependencies _buildWithoutProjects() {
  final AppDependencies withProjects = buildGalleryDependencies();
  return replaceRepositories(
    withProjects,
    projectRepository: buildProjectRepositoryOver(
      withProjects,
      const <Project>[],
    ),
  );
}

List<Project> _listCurrentProjects(AppDependencies dependencies) {
  return dependencies.projectRepository.listProjects(
    dependencies.workspaceRepository.currentWorkspace().id,
  );
}

Future<AppNavigation> _openNewWork(
  WidgetTester tester, {
  required AppRoute route,
  required AppDependencies dependencies,
}) async {
  final AppNavigation navigation = await pumpApp(
    tester,
    size: desktopSize,
    route: SectionRoute(route.section),
    dependencies: dependencies,
  );
  navigation.openRoute(route);
  await pumpFrames(tester);
  return navigation;
}

bool _showsProjectForm(AppRoute route) {
  return route is! ItemDraftingRoute;
}

void main() {
  testWidgets('test_build_route_screen_property_new_work_opens_its_own_page', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(7301);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AppRoute route = pickOne(random, _newWorkScreens.keys.toList());
      final AppDependencies dependencies = random.nextBool()
          ? buildGalleryDependencies()
          : _buildWithoutProjects();

      await _openNewWork(tester, route: route, dependencies: dependencies);

      expect(find.byType(NewProjectScreen), findsNothing, reason: '$route');
      expect(find.byType(_newWorkScreens[route]!), findsOneWidget);
    }
  });

  testWidgets(
    'test_build_route_screen_property_empty_workspace_gets_project',
    (WidgetTester tester) async {
      final Random random = seededRandom(7302);
      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final AppRoute route = pickOne(random, _newWorkScreens.keys.toList());
        final AppDependencies dependencies = _buildWithoutProjects();

        final AppNavigation navigation = await _openNewWork(
          tester,
          route: route,
          dependencies: dependencies,
        );

        final Project made = _listCurrentProjects(dependencies).single;
        expect(made.name, firstProjectName);
        expect(made.repositories, isEmpty);
        if (_showsProjectForm(route)) {
          expect(findFieldText('Project', made.name), findsOneWidget);
        }
        navigation.openSection(const SectionRoute(AppSection.projects));
        await pumpFrames(tester);
        expect(find.text(made.name), findsWidgets);
      }
    },
  );

  testWidgets('test_build_route_screen_property_rebuilds_make_one_project', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(7303);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AppRoute route = pickOne(random, _newWorkScreens.keys.toList());
      final AppDependencies dependencies = _buildWithoutProjects();
      final AppNavigation navigation = await _openNewWork(
        tester,
        route: route,
        dependencies: dependencies,
      );

      final int rebuildCount = 1 + random.nextInt(_largestRebuildCount);
      for (int rebuild = 0; rebuild < rebuildCount; rebuild += 1) {
        final Size size = rebuild.isEven ? phoneSize : desktopSize;
        useViewSize(tester, size);
        await pumpFrames(tester);
      }

      expect(_listCurrentProjects(dependencies), hasLength(1));
      expect(find.byType(_newWorkScreens[route]!), findsOneWidget);
      expect(navigation.currentRoute, route);
    }
  });

  testWidgets(
    'test_build_route_screen_property_computer_project_gets_new_folder',
    (WidgetTester tester) async {
      final Random random = seededRandom(7304);
      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final AppRoute route = pickOne(random, _newWorkScreens.keys.toList());
        final AppDependencies dependencies = replaceRepositories(
          _buildWithoutProjects(),
          folderPicker: FixedFolderPicker(null),
        );

        await _openNewWork(tester, route: route, dependencies: dependencies);

        final Project made = _listCurrentProjects(dependencies).single;
        final LocalFolderAddress folder = parseLocalFolderAddress(
          made.repositories.single.address,
        )!;
        expect(folder.path, '$fixedNewProjectsFolder/${made.name}');
        expect(find.byType(_newWorkScreens[route]!), findsOneWidget);
      }
    },
    variant: TargetPlatformVariant.only(TargetPlatform.macOS),
  );

  test('test_build_route_screen_property_new_project_opens_the_form', () {
    final Random random = seededRandom(7305);
    final AppNavigation navigation = AppNavigation(
      initialRoute: const SectionRoute(AppSection.projects),
    );

    for (int i = 0; i < propertyIterations; i += 1) {
      final AppDependencies dependencies = random.nextBool()
          ? buildGalleryDependencies()
          : _buildWithoutProjects();

      final Widget screen = buildRouteScreen(
        route: const NewProjectRoute(),
        dependencies: dependencies,
        navigation: navigation,
        runWindowOpener: null,
      );

      expect(screen, isA<NewProjectScreen>());
    }
  });
}
