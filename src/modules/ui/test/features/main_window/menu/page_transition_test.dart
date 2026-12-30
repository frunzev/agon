import 'dart:math';

import 'package:agent_orchestration/features/main_window/menu/rising_page.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:agent_orchestration/shared/theme/app_palettes.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/app_theme.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/fakes.dart';
import '../../../support/random_inputs.dart';

const String _jobsTitle = 'Jobs';

bool _isPaperBox(Widget widget) {
  return widget is ColoredBox && widget.color == darkAppColors.paper;
}

Widget _buildNavigatorShowing(String screenText) {
  return MaterialApp(
    theme: buildLightAppTheme(),
    home: Navigator(
      pages: <Page<Object?>>[
        RisingPage(
          key: const ValueKey<String>('only page'),
          child: Text(screenText),
        ),
      ],
      onDidRemovePage: _ignoreRemovedPage,
    ),
  );
}

void _ignoreRemovedPage(Page<Object?> page) {}

Future<int> _openJobsPartway(WidgetTester tester, Random random) async {
  final AppNavigation navigation = await pumpApp(
    tester,
    size: desktopSize,
    route: const SectionRoute(AppSection.tasks),
    dependencies: buildGalleryDependencies(),
  );

  navigation.openSection(const SectionRoute(AppSection.jobs));
  await tester.pump();
  final int progressMilliseconds = random.nextInt(
    AppDurations.enter.inMilliseconds,
  );
  await tester.pump(Duration(milliseconds: progressMilliseconds));
  return progressMilliseconds;
}

void main() {
  testWidgets('test_rising_page_property_rebuilt_page_shows_its_new_screen', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(7502);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final String firstText = 'screen ${random.nextInt(1000)}';
      final String secondText = '$firstText then ${random.nextInt(1000)}';

      await tester.pumpWidget(_buildNavigatorShowing(firstText));
      await tester.pump(AppDurations.enter);
      await tester.pumpWidget(_buildNavigatorShowing(secondText));
      await tester.pump();

      expect(find.text(secondText), findsOneWidget);
      expect(find.text(firstText), findsNothing);
    }
  });

  testWidgets(
    'test_open_section_property_new_page_hides_the_old_one_at_once',
    (WidgetTester tester) async {
      final Random random = seededRandom(7501);

      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final int progressMilliseconds = await _openJobsPartway(
          tester,
          random,
        );

        final Finder newPageTitle = find.text(_jobsTitle).last;
        final Finder coveringBox = find.ancestor(
          of: newPageTitle,
          matching: find.byWidgetPredicate(_isPaperBox),
        );
        expect(coveringBox, findsWidgets, reason: '$progressMilliseconds');

        final Size navigatorSize = tester.getSize(find.byType(Navigator).last);
        final Size coveredSize = tester.getSize(coveringBox.last);
        expect(coveredSize, navigatorSize, reason: '$progressMilliseconds');

        await tester.pump(AppDurations.enter);
      }
    },
  );

  testWidgets('test_rising_page_property_reduced_motion_shows_it_at_once', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(7503);
    tester.platformDispatcher.accessibilityFeaturesTestValue =
        const FakeAccessibilityFeatures(disableAnimations: true);
    addTearDown(tester.platformDispatcher.clearAccessibilityFeaturesTestValue);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      await _openJobsPartway(tester, random);

      final Finder fades = find.ancestor(
        of: find.text(_jobsTitle).last,
        matching: find.byType(FadeTransition),
      );
      for (final FadeTransition fade in tester.widgetList<FadeTransition>(
        fades,
      )) {
        expect(fade.opacity.value, 1);
      }
      await tester.pump(AppDurations.enter);
    }
  });
}
