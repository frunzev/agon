import 'dart:math';

import 'package:agent_orchestration/features/projects/browse_files/files_page_parts.dart';
import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/widgets/page_header.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../shared/bridge/support/hostile_texts.dart';
import '../../../support/random_inputs.dart';
import '../../../support/widget_harness.dart';
import 'files_screen_pumps.dart';
import 'files_screen_repositories.dart';
import 'files_screen_scenarios.dart';
import 'project_files_screen_steps.dart';
import 'support/files_screen_closing_checks.dart';
import 'support/opened_files_screens.dart';
import 'support/unsettled_files_screen_pumps.dart';

const String _readOnlySummary = 'Read only';

void main() {
  testWidgets('test_project_files_screen_init_state_property_opens_once', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(735007);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final OpenedFilesScreen opened = await openRandomFilesScreen(
        tester,
        random,
        randomFilesScreenScenario,
      );

      expect(opened.files.countAsked(FileOperation.open), 1);
      expect(opened.files.preferredRunners, <Object?>[
        opened.scenario.route.preferredRunnerId,
      ]);
    }
  });

  testWidgets('test_project_files_screen_init_state_property_asks_at_once', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(735008);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final FilesScreenScenario scenario = randomFilesScreenScenario(random);
      final ScreenFileRepository files = scenario.buildFileRepository();
      files.heldOperations.add(FileOperation.open);
      await pumpFilesScreenUnsettled(
        tester,
        size: randomScreenSize(random),
        screen: buildProjectFilesScreenFor(scenario, files),
      );

      expect(files.askedOperations, <FileOperation>[FileOperation.open]);
      files.releaseHeldAnswers();
      await settleFilesScreen(tester);
    }
  });

  testWidgets(
    'test_project_files_screen_init_state_property_resize_no_reopen',
    (WidgetTester tester) async {
      final Random random = seededRandom(735009);

      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final FilesScreenScenario scenario = randomFilesScreenScenario(random);
        final ScreenFileRepository files = await pumpProjectFilesAt(
          tester,
          scenario: scenario,
          size: randomScreenSize(random),
        );
        useViewSize(tester, randomScreenSize(random));
        await settleFilesScreen(tester);

        expect(files.countAsked(FileOperation.open), 1);
        expect(tester.takeException(), isNull);
      }
    },
  );

  testWidgets('test_project_files_screen_dispose_property_no_late_requests', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(735010);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final FilesScreenScenario scenario = randomFilesScreenScenario(random);
      final ScreenFileRepository files = scenario.buildFileRepository();
      final FileOperation held = pickOne(random, FileOperation.values);
      files.heldOperations.add(held);
      await pumpFilesScreen(
        tester,
        size: randomScreenSize(random),
        screen: buildProjectFilesScreenFor(scenario, files),
      );
      final int askedBeforeClosing = files.askedOperations.length;
      await closeFilesScreen(tester);
      files.releaseHeldAnswers();
      await settleFilesScreen(tester);

      expect(
        files.askedOperations.length,
        askedBeforeClosing,
        reason: '$held',
      );
      expect(tester.takeException(), isNull);
    }
  });

  testWidgets('test_project_files_screen_dispose_property_releases_the_tree', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(735011);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final FilesScreenScenario scenario = randomFilePageScenario(random);
      await pumpFilesScreen(
        tester,
        size: randomScreenSize(random),
        screen: buildProjectFilesScreenFor(
          scenario,
          scenario.buildFileRepository(),
        ),
      );

      await expectClosingReleasesTheTree(tester);
    }
  });

  testWidgets('test_project_files_screen_dispose_property_any_moment_quiet', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(735012);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final FilesScreenScenario scenario = randomFilesScreenScenario(random);

      await expectClosingAtRandomMomentIsQuiet(
        tester,
        random: random,
        screen: buildProjectFilesScreenFor(
          scenario,
          scenario.buildFileRepository(),
        ),
      );
    }
  });

  testWidgets('test_project_files_screen_build_property_fits_every_size', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(735013);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final FilesScreenScenario scenario = randomFilesScreenScenario(random);
      final Size size = randomScreenSize(random);
      await pumpFilesScreen(
        tester,
        size: size,
        screen: buildProjectFilesScreenFor(
          scenario,
          scenario.buildFileRepository(),
        ),
      );

      expect(tester.takeException(), isNull, reason: '$size');
      expect(find.text(filesPageTitle), findsOneWidget);
      expect(
        find.textContaining(_readOnlySummary, findRichText: true),
        findsOneWidget,
      );
    }
  });

  testWidgets('test_project_files_screen_build_property_back_names_project', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(735014);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final FilesScreenScenario scenario = randomFilesScreenScenario(random);
      final AppNavigation navigation = navigationToProjectFiles(scenario);
      await pumpFilesScreen(
        tester,
        size: randomScreenSize(random),
        screen: buildProjectFilesScreen(
          scenario: scenario,
          fileRepository: scenario.buildFileRepository(),
          navigation: navigation,
        ),
      );
      final PageHeader header = tester.widget(find.byType(PageHeader));
      header.backLink!.onPressed();

      expect(header.backLink!.label, scenario.project.name);
      expect(navigation.routes, <AppRoute>[
        const ProjectRoute(scenarioProjectId),
      ]);
    }
  });

  testWidgets('test_project_files_screen_build_property_problem_iff_refused', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(735015);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final FilesScreenScenario scenario = randomFilesScreenScenario(random);
      final ScreenFileRepository files = scenario.buildFileRepository();
      final bool isRefused = random.nextBool();
      final String message = 'refused ${randomHostileText(random)}';
      if (isRefused) {
        files.refusals[FileOperation.open] = PeopleFacingRefusal(message);
      }
      await pumpFilesScreen(
        tester,
        size: randomScreenSize(random),
        screen: buildProjectFilesScreenFor(scenario, files),
      );

      final Iterable<FilesProblem> problems = tester.widgetList(
        find.byType(FilesProblem),
      );
      expect(problems.length, isRefused ? 1 : 0);
      if (isRefused) {
        expect(problems.single.text, message);
      }
    }
  });
}
