import 'dart:math';

import 'package:agent_orchestration/features/agents/edit_rules/project_rules.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:agent_orchestration/shared/presentation/identifier_text.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/form_finders.dart';
import '../../../support/random_inputs.dart';
import '../../../support/screens/back_link_steps.dart';
import 'project_screen_inputs.dart';

Future<ShownProjectPage?> _browseFilesOfRandomProject(
  WidgetTester tester,
  Random random,
) async {
  final ShownProjectPage page = await pumpRandomProjectPage(tester, random);
  if (page.project.repositories.isEmpty) {
    return null;
  }

  await tapVisible(tester, find.byTooltip('Browse files'));
  await pumpFrames(tester);
  return page;
}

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

  testWidgets('test_project_screen_property_icon_buttons_need_a_repository', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1051111);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ShownProjectPage page = await pumpRandomProjectPage(
        tester,
        random,
      );
      final Finder requirements = find.byTooltip('Requirements');
      if (page.project.repositories.isEmpty) {
        expect(requirements, findsNothing);
        expect(find.byTooltip('Browse files'), findsNothing);
        continue;
      }

      expect(find.bySemanticsLabel('Requirements'), findsOneWidget);
      expect(find.bySemanticsLabel('Browse files'), findsOneWidget);
      await tapVisible(tester, requirements);
      await pumpFrames(tester);

      expect(page.navigation.routes, <AppRoute>[
        ProjectRoute(page.project.id),
        ProjectRequirementsRoute(projectId: page.project.id),
      ]);
    }
  });

  testWidgets('test_build_rules_row_property_counts_and_opens_the_rules', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1051112);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ShownProjectPage page = await pumpRandomProjectPage(
        tester,
        random,
      );
      if (page.project.repositories.isEmpty) {
        continue;
      }
      final String counts = describeRuleCounts(
        findProjectRules(
          page.dependencies.ruleRepository.listRules(),
          page.project,
        ),
      );

      await tapVisible(tester, find.text(counts));
      await pumpFrames(tester);

      expect(page.navigation.routes, <AppRoute>[
        ProjectRoute(page.project.id),
        ProjectRulesRoute(page.project.id),
      ]);
    }
  });
}
