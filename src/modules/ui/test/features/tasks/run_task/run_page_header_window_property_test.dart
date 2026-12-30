import 'dart:math';

import 'package:agent_orchestration/features/tasks/run_task/run_page_header.dart';
import 'package:agent_orchestration/features/tasks/shared/open_files_button.dart';
import 'package:agent_orchestration/shared/data/rules/run_lifecycle.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/widgets/app_icon_button.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/random_inputs.dart';
import 'support/run_page_header_pages.dart';

Future<void> _tapNewWindow(WidgetTester tester) async {
  await tester.tap(find.byTooltip(openInNewWindowLabel));
  await pumpFrames(tester);
}

void main() {
  testWidgets('test_build_new_window_action_property_needs_an_opener', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1141401);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final bool hasOpener = random.nextBool();
      final RunPageCase page = randomRunPageCase(random);

      await openRunPageInMainWindow(
        tester,
        random: random,
        page: page,
        routesBelow: randomRoutesBelowRun(random),
        opener: hasOpener ? RecordingRunWindowOpener() : null,
      );

      expect(tester.takeException(), isNull);
      expect(
        find.byTooltip(openInNewWindowLabel),
        hasOpener && isRunActive(page.run) ? findsOneWidget : findsNothing,
      );
    }
  });

  testWidgets('test_build_new_window_action_property_follows_open_files', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1141402);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      await openRunPageInMainWindow(
        tester,
        random: random,
        page: randomActiveRunPageCase(random),
        routesBelow: randomRoutesBelowRun(random),
        opener: RecordingRunWindowOpener(),
      );

      final Iterable<AppIconButton> buttons = tester.widgetList<AppIconButton>(
        find.descendant(
          of: find.byType(RunPageHeader),
          matching: find.byType(AppIconButton),
        ),
      );
      final List<String> labels = <String>[
        for (final AppIconButton button in buttons) button.label,
      ];
      expect(labels, <String>[
        openFilesLabel,
        if (labels.contains(changedFilesLabel)) changedFilesLabel,
        if (labels.contains(taskTerminalLabel)) taskTerminalLabel,
        openInNewWindowLabel,
      ]);
    }
  });

  testWidgets('test_build_new_window_action_property_run_windows_hide_it', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1141403);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      await openRunPageInRunWindow(
        tester,
        page: randomActiveRunPageCase(random),
      );

      expect(tester.takeException(), isNull);
      expect(find.byTooltip(openInNewWindowLabel), findsNothing);
    }
  });

  testWidgets('test_move_to_new_window_property_opens_this_run_once', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1141404);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final RunPageCase page = randomActiveRunPageCase(random);
      final RecordingRunWindowOpener opener = RecordingRunWindowOpener();
      await openRunPageInMainWindow(
        tester,
        random: random,
        page: page,
        routesBelow: randomRoutesBelowRun(random),
        opener: opener,
      );

      await _tapNewWindow(tester);

      expect(opener.openedRuns, <(Object, String)>[
        (page.run.id, page.task.title),
      ]);
    }
  });

  testWidgets('test_move_to_new_window_property_main_window_shows_tasks', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1141405);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AppNavigation navigation = await openRunPageInMainWindow(
        tester,
        random: random,
        page: randomActiveRunPageCase(random),
        routesBelow: randomRoutesBelowRun(random),
        opener: RecordingRunWindowOpener(),
      );

      await _tapNewWindow(tester);

      expect(tester.takeException(), isNull);
      expect(navigation.currentRoute, tasksSectionRoute);
      expect(find.byType(RunPageHeader), findsNothing);
    }
  });

  testWidgets('test_move_to_new_window_property_keeps_the_pages_below', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1141406);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final List<AppRoute> below = randomRoutesBelowRun(random);
      final AppNavigation navigation = await openRunPageInMainWindow(
        tester,
        random: random,
        page: randomActiveRunPageCase(random),
        routesBelow: below,
        opener: RecordingRunWindowOpener(),
      );

      await _tapNewWindow(tester);

      final List<AppRoute> expected = below.last == tasksSectionRoute
          ? below
          : <AppRoute>[...below, tasksSectionRoute];
      expect(navigation.routes, expected);
    }
  });
}
