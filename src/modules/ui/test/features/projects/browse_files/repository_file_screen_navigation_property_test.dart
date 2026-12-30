import 'dart:math';

import 'package:agent_orchestration/features/projects/browse_files/path_breadcrumb.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/presentation/identifier_text.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import 'files_screen_pumps.dart';
import 'files_screen_scenarios.dart';
import 'repository_file_screen_steps.dart';
import 'support/opened_random_file_pages.dart';

void _expectBreadcrumbReturnsToFiles(
  WidgetTester tester,
  OpenedFilePage opened,
) {
  tester.widget<PathBreadcrumb>(find.byType(PathBreadcrumb)).onPressed();

  expect(opened.navigation.routes, <AppRoute>[
    const ProjectRoute(scenarioProjectId),
    opened.page.$1.route,
  ]);
}

void main() {
  testWidgets('test_repository_file_screen_return_to_files_property_pops', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(742001);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final OpenedFilePage opened = await openRandomStackedFilePage(
        tester,
        random,
      );

      _expectBreadcrumbReturnsToFiles(tester, opened);
    }
  });

  testWidgets('test_repository_file_screen_return_to_files_property_alone', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(742002);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final OpenedFilePage opened = await openRandomFilePageAbove(
        tester,
        random,
        routesBelow: <AppRoute>[const ProjectRoute(scenarioProjectId)],
      );

      _expectBreadcrumbReturnsToFiles(tester, opened);
    }
  });

  testWidgets('test_repository_file_screen_return_to_files_property_tap', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(742003);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final OpenedFilePage opened = await openRandomStackedFilePage(
        tester,
        random,
      );
      final FilePage page = opened.page;
      final Finder crumb = find.descendant(
        of: find.byType(PathBreadcrumb),
        matching: find.text(
          describeRepositoryPath(page.$2.filesRoute.repositoryAddress),
        ),
      );
      await tester.tap(crumb);
      await settleFilesScreen(tester);

      expect(opened.navigation.currentRoute, page.$1.route);
      expect(opened.navigation.routes.length, 2);
    }
  });

  testWidgets('test_repository_file_screen_show_other_files_property_leaves', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(742004);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final FilePageWithPickedBranch picked =
          await openStackedPageAndPickBranch(tester, random);
      final List<AppRoute> routes = picked.navigation.routes;

      expect(routes.length, 2);
      expect(routes.whereType<RepositoryFileRoute>(), isEmpty);
      expect(routes.first, const ProjectRoute(scenarioProjectId));
    }
  });

  testWidgets('test_repository_file_screen_show_other_files_property_alone', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(742005);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final OpenedFilePage opened = await openRandomFilePageAbove(
        tester,
        random,
        routesBelow: const <AppRoute>[],
      );
      final Repository picked = pickRandomRepository(
        tester,
        random,
        opened.page,
      );

      expect(opened.navigation.routes, <AppRoute>[
        ProjectFilesRoute(
          projectId: scenarioProjectId,
          repositoryAddress: picked.address,
        ),
      ]);
    }
  });

  testWidgets('test_repository_file_screen_show_other_files_property_order', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(742006);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final FilePageWithPickedRepository chosen =
          await openStackedPageAndPickRepository(tester, random);

      expect(chosen.navigation.routes, <AppRoute>[
        const ProjectRoute(scenarioProjectId),
        ProjectFilesRoute(
          projectId: scenarioProjectId,
          repositoryAddress: chosen.picked.address,
        ),
      ]);
    }
  });
}
