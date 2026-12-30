import 'dart:math';

import 'package:agent_orchestration/features/tasks/run_task/run_page_header.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/widgets/page_header.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/random_inputs.dart';
import 'support/random_run_page_openings.dart';
import 'support/run_page_header_pages.dart';

Finder _findTasksLink() {
  return find.descendant(
    of: find.byType(RunPageHeader),
    matching: find.byType(BackLinkButton),
  );
}

Future<void> _tapTasksLink(WidgetTester tester) async {
  await tester.ensureVisible(_findTasksLink());
  await tester.tap(_findTasksLink());
  await pumpFrames(tester);
}

void main() {
  testWidgets('test_offer_tasks_link_property_main_windows_offer_tasks', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1141304);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      await openRandomRunPageInMainWindow(tester, random);

      expect(tester.takeException(), isNull);
      final BackLinkButton link = tester.widget(_findTasksLink());
      expect(link.link.label, 'Tasks');
    }
  });

  testWidgets('test_offer_tasks_link_property_run_windows_offer_none', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1141305);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      await openRandomRunPageInRunWindow(tester, random);

      expect(tester.takeException(), isNull);
      expect(find.byType(RunWindowHeader), findsOneWidget);
      expect(find.byType(BackLinkButton), findsNothing);
    }
  });

  testWidgets('test_offer_tasks_link_property_tapping_lands_on_tasks', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1141306);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final OpenedRunPage opened = await openRandomRunPageInMainWindow(
        tester,
        random,
      );

      await _tapTasksLink(tester);

      expect(tester.takeException(), isNull);
      expect(opened.navigation.currentRoute, tasksSectionRoute);
      expect(find.byType(RunPageHeader), findsNothing);
    }
  });

  testWidgets('test_return_to_tasks_property_closes_the_run_over_tasks', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1141307);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AppNavigation navigation = await openRunPageInMainWindow(
        tester,
        random: random,
        page: randomRunPageCase(random),
        routesBelow: const <AppRoute>[tasksSectionRoute],
        opener: null,
      );

      await _tapTasksLink(tester);

      expect(navigation.routes, const <AppRoute>[tasksSectionRoute]);
    }
  });

  testWidgets('test_return_to_tasks_property_replaces_the_run_elsewhere', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1141308);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AppRoute below = pickOne(random, otherSectionRoutes);
      final AppNavigation navigation = await openRunPageInMainWindow(
        tester,
        random: random,
        page: randomRunPageCase(random),
        routesBelow: <AppRoute>[below],
        opener: null,
      );

      await _tapTasksLink(tester);

      expect(navigation.routes, <AppRoute>[below, tasksSectionRoute]);
    }
  });

  testWidgets('test_return_to_tasks_property_never_leaves_a_run_route', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1141309);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final OpenedRunPage opened = await openRandomRunPageInMainWindow(
        tester,
        random,
      );

      await _tapTasksLink(tester);

      expect(
        opened.navigation.routes,
        isNot(contains(TaskRunRoute(opened.page.run.id))),
      );
      expect(opened.navigation.routes.whereType<TaskRunRoute>(), isEmpty);
    }
  });
}
