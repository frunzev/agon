import 'dart:math';

import 'package:agent_orchestration/features/projects/browse_files/file_pickers.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/data/models/repository_files.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/presentation/identifier_text.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import 'file_screen_steps.dart';
import 'files_screen_pumps.dart';
import 'files_screen_repositories.dart';
import 'files_screen_scenarios.dart';
import 'project_files_screen_steps.dart';
import 'support/opened_files_screens.dart';

typedef _RepositoryChoice = ({
  FilesScreenScenario scenario,
  AppNavigation navigation,
  Repository picked,
});

Future<_RepositoryChoice> _openAndPickRepository(
  WidgetTester tester,
  Random random,
) async {
  final OpenedFilesScreen opened = await openRandomFilesScreen(
    tester,
    random,
    randomFilesScreenScenario,
  );
  final Repository picked = pickOne(
    random,
    opened.scenario.project.repositories,
  );
  return (
    scenario: opened.scenario,
    navigation: opened.navigation,
    picked: picked,
  );
}

void _chooseRepository(WidgetTester tester, Repository picked) {
  tester
      .widget<RepositoryPicker>(find.byType(RepositoryPicker))
      .onChosen(picked.address);
}

String _chooseRandomBranch(
  WidgetTester tester,
  Random random,
  FilesScreenScenario scenario,
) {
  final String branch = pickOne(random, listBranchesOf(scenario));
  tester.widget<BranchPicker>(find.byType(BranchPicker)).onChosen(branch);
  return branch;
}

void main() {
  testWidgets('test_project_files_screen_choose_repository_property_bare', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(738004);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _RepositoryChoice choice = await _openAndPickRepository(
        tester,
        random,
      );
      _chooseRepository(tester, choice.picked);

      expect(choice.navigation.routes, <AppRoute>[
        const ProjectRoute(scenarioProjectId),
        ProjectFilesRoute(
          projectId: scenarioProjectId,
          repositoryAddress: choice.picked.address,
        ),
      ]);
    }
  });

  testWidgets('test_project_files_screen_choose_repository_property_drops', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(738005);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _RepositoryChoice choice = await _openAndPickRepository(
        tester,
        random,
      );
      _chooseRepository(tester, choice.picked);

      final ProjectFilesRoute route =
          choice.navigation.currentRoute as ProjectFilesRoute;
      expect(route.branch, isNull);
      expect(route.preferredRunnerId, isNull);
      expect(route.projectId, scenarioProjectId);
    }
  });

  testWidgets('test_project_files_screen_choose_repository_property_menu', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(738006);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _RepositoryChoice choice = await _openAndPickRepository(
        tester,
        random,
      );
      if (choice.picked.address == choice.scenario.route.repositoryAddress) {
        continue;
      }
      await choosePickerOption(
        tester,
        label: repositoryPickerLabel,
        option: describeRepositoryPath(choice.picked.address),
      );

      final ProjectFilesRoute route =
          choice.navigation.currentRoute as ProjectFilesRoute;
      expect(route.repositoryAddress, choice.picked.address);
      expect(choice.navigation.routes.length, 2);
    }
  });

  testWidgets('test_project_files_screen_choose_branch_property_runner_kept', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(738007);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final OpenedFilesScreen opened = await openRandomFilesScreen(
        tester,
        random,
        randomFilePageScenario,
      );
      final String branch = _chooseRandomBranch(
        tester,
        random,
        opened.scenario,
      );

      final FilesFromRunner source =
          opened.scenario.source! as FilesFromRunner;
      expect(
        opened.navigation.currentRoute,
        ProjectFilesRoute(
          projectId: scenarioProjectId,
          repositoryAddress: opened.scenario.route.repositoryAddress,
          branch: branch,
          preferredRunnerId: source.runnerId,
        ),
      );
    }
  });

  testWidgets('test_project_files_screen_choose_branch_property_replaces', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(738008);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final OpenedFilesScreen opened = await openRandomFilesScreen(
        tester,
        random,
        randomFilePageScenario,
      );
      _chooseRandomBranch(tester, random, opened.scenario);

      expect(opened.navigation.routes.length, 2);
      expect(
        opened.navigation.routes.first,
        const ProjectRoute(scenarioProjectId),
      );
    }
  });

  testWidgets('test_project_files_screen_choose_branch_property_menu', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(738009);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final FilesScreenScenario scenario = replaceWithPlainBranches(
        randomFilePageScenario(random),
      );
      final (
        AppNavigation navigation,
        ScreenFileRepository _,
      ) = await openProjectFiles(
        tester,
        scenario: scenario,
        size: randomScreenSize(random),
      );
      final String chosen = predictInitialBranch(scenario)!;
      final String other = pickOne(random, <String>[
        for (final String branch in plainBranches)
          if (branch != chosen) branch,
      ]);
      await choosePickerOption(
        tester,
        label: branchPickerLabel,
        option: other,
      );

      final ProjectFilesRoute route =
          navigation.currentRoute as ProjectFilesRoute;
      expect(route.branch, other);
    }
  });
}
