import 'dart:math';

import 'package:agent_orchestration/features/projects/add_project/projects_screen.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:agent_orchestration/shared/presentation/name_order.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_row_main.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../shared/bridge/support/hostile_texts.dart';
import '../../../support/app_harness.dart';
import '../../../support/gallery/gallery_workspaces.dart';
import '../../../support/list_harness.dart';
import '../../../support/random_inputs.dart';
import '../../../support/screens/random_page_windows.dart';
import 'project_screen_inputs.dart';

const SectionRoute projectsSectionRoute = SectionRoute(AppSection.projects);
const int _largestProjectCount = 9;

typedef ProjectsPage = ({
  AppDependencies dependencies,
  AppNavigation navigation,
  Size window,
});

List<Project> randomWorkspaceProjects(Random random) {
  final int count = random.nextInt(_largestProjectCount);
  return <Project>[
    for (int index = 0; index < count; index += 1)
      Project(
        id: ProjectId('p-${random.nextInt(1 << 20)}-$index'),
        workspaceId: pickOne(random, galleryWorkspaces).id,
        name: 'p${randomHostileText(random)}',
        repositories: randomScreenRepositories(random),
        approvalPolicy: null,
      ),
  ];
}

Future<ProjectsPage> openProjectsPage(WidgetTester tester, Random random) {
  return openProjectsPageListing(
    tester,
    random,
    projects: randomWorkspaceProjects(random),
  );
}

Future<ProjectsPage> openProjectsPageListing(
  WidgetTester tester,
  Random random, {
  required List<Project> projects,
}) async {
  final AppDependencies dependencies = buildDependenciesWithProjects(projects);
  final Size window = randomPageWindowSize(random);
  await tester.pumpWidget(const SizedBox.shrink());
  final AppNavigation navigation = await pumpApp(
    tester,
    size: window,
    route: projectsSectionRoute,
    dependencies: dependencies,
  );
  return (dependencies: dependencies, navigation: navigation, window: window);
}

List<Project> listCurrentProjects(ProjectsPage page) {
  final Workspace workspace = page.dependencies.workspaceRepository
      .currentWorkspace();
  return orderByName(
    page.dependencies.projectRepository.listProjects(workspace.id),
    (Project project) => project.name,
  );
}

Finder findProjectRowMains() {
  return find.descendant(
    of: find.byType(ProjectsScreen),
    matching: find.byType(ListRowMain),
  );
}

List<String> readProjectRowTitles(WidgetTester tester) {
  return <String>[
    for (final ListRowMain row in tester.widgetList<ListRowMain>(
      findProjectRowMains(),
    ))
      row.title,
  ];
}

List<String> listProjectNames(List<Project> projects) {
  return <String>[for (final Project project in projects) project.name];
}
