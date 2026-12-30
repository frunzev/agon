import 'dart:math';

import 'package:agent_orchestration/features/main_window/menu/bottom_tabs.dart';
import 'package:agent_orchestration/features/main_window/menu/rail_workspace_header.dart';
import 'package:agent_orchestration/features/main_window/menu/side_rail.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:agent_orchestration/shared/theme/layout_size.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/fakes.dart';
import '../../../support/gallery/gallery_identifiers.dart';
import '../../../support/random_inputs.dart';
import '../../../support/random_windows.dart';
import '../../../support/run_window_harness.dart';
import '../../../support/widget_harness.dart';

const int _mostOpenedPages = 3;

List<AppRoute> galleryRoutes() {
  return <AppRoute>[
    const SectionRoute(AppSection.tasks),
    const TaskDetailRoute(GalleryTaskIds.cleanUpBranches),
    const TaskRunRoute(GalleryRunIds.release42),
    const TaskRunRoute(GalleryRunIds.release41),
    const TaskRunRoute(GalleryRunIds.release42),
    const SectionRoute(AppSection.jobs),
    const JobDetailRoute(GalleryTaskIds.updateDependencies),
    const SectionRoute(AppSection.approvals),
    const SectionRoute(AppSection.more),
    const SectionRoute(AppSection.projects),
    const SectionRoute(AppSection.devices),
    const SectionRoute(AppSection.settings),
  ];
}

final List<AppSection> _railSections = <AppSection>[
  for (final RailGroup group in railGroups) ...group.sections,
];

void main() {
  testWidgets('test_app_shell_property_rail_from_768_and_tabs_below', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(3101);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AppAtWidth app = await pumpAppAtRandomWidth(
        tester,
        random: random,
        route: const SectionRoute(AppSection.tasks),
        dependencies: buildGalleryDependencies(),
      );
      final bool isCompact = LayoutSize.forWidth(app.width).isCompact;

      expect(find.byType(BottomTabs).evaluate().isNotEmpty, isCompact);
      expect(find.byType(SideRail).evaluate().isNotEmpty, !isCompact);
    }
  });

  testWidgets('test_screens_property_render_without_overflow_at_any_size', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(3102);
    final List<AppRoute> routes = galleryRoutes();

    for (int i = 0; i < routes.length * 2; i += 1) {
      final Size size = Size(
        randomWidth(random, least: narrowestWidth, most: widestWidth),
        randomWidth(random, least: 640, most: 1100),
      );
      await pumpApp(
        tester,
        size: size,
        route: routes[i % routes.length],
        dependencies: buildGalleryDependencies(),
      );
      await pumpFrames(tester);

      expect(
        tester.takeException(),
        isNull,
        reason: '$size ${routes[i % routes.length]}',
      );
    }
  });

  testWidgets('test_bottom_tabs_property_each_tab_opens_its_section', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(3103);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AppNavigation navigation = await pumpApp(
        tester,
        size: phoneSize,
        route: const SectionRoute(AppSection.tasks),
        dependencies: buildGalleryDependencies(),
      );
      final AppSection section = pickOne(random, bottomTabSections);
      await tester.tap(
        find.descendant(
          of: find.byType(BottomTabs),
          matching: find.text(section.label),
        ),
      );
      await pumpFrames(tester);

      expect(navigation.currentRoute, SectionRoute(section));
    }
  });

  testWidgets('test_side_rail_property_each_link_opens_its_section', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(3104);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AppNavigation navigation = await pumpApp(
        tester,
        size: desktopSize,
        route: const SectionRoute(AppSection.tasks),
        dependencies: buildGalleryDependencies(),
      );
      final AppSection section = pickOne(random, _railSections);
      await tester.tap(
        find.descendant(
          of: find.byType(SideRail),
          matching: find.text(section.label),
        ),
      );
      await pumpFrames(tester);

      expect(navigation.currentRoute, SectionRoute(section));
    }
  });

  testWidgets('test_open_workspace_switcher_property_rail_name_opens_it', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(3105);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final SectionRoute start = SectionRoute(pickOne(random, _railSections));
      final AppNavigation navigation = await pumpApp(
        tester,
        size: desktopSize,
        route: start,
        dependencies: buildGalleryDependencies(),
      );
      await tester.tap(find.byType(RailWorkspaceHeader));
      await pumpFrames(tester);

      expect(navigation.routes, <AppRoute>[
        start,
        const WorkspaceSwitcherRoute(),
      ]);
    }
  });

  testWidgets('test_pop_content_page_property_system_back_closes_one_page', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(3106);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AppAtWidth app = await pumpAppAtRandomWidth(
        tester,
        random: random,
        route: const SectionRoute(AppSection.tasks),
        dependencies: removeApprovals(buildGalleryDependencies()),
      );
      final AppNavigation navigation = app.navigation;
      for (int j = 0; j <= random.nextInt(_mostOpenedPages); j += 1) {
        navigation.openRoute(pickOne(random, galleryRoutes()));
        await pumpFrames(tester);
      }

      while (navigation.routes.length > 1) {
        final List<AppRoute> below = navigation.routes.sublist(
          0,
          navigation.routes.length - 1,
        );
        await tester.binding.handlePopRoute();
        await pumpFrames(tester);

        expect(navigation.routes, below);
      }
    }
  });
}
