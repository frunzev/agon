import 'dart:math';

import 'package:agent_orchestration/features/main_window/notices/app_notice.dart';
import 'package:agent_orchestration/features/main_window/notices/app_notice_card.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/fakes.dart';
import '../../../support/random_inputs.dart';
import '../../../support/screens/refused_action_properties.dart';

const List<AppSection> _sectionsWithNotices = <AppSection>[
  AppSection.jobs,
  AppSection.projects,
  AppSection.workflows,
  AppSection.settings,
];

Future<AppNavigation> _openRandomSection(
  WidgetTester tester,
  Random random,
) async {
  await tester.pumpWidget(const SizedBox.shrink());
  return await pumpAppWithNotices(
    tester,
    size: random.nextBool() ? desktopSize : phoneSize,
    route: SectionRoute(pickOne(random, _sectionsWithNotices)),
    dependencies: buildGalleryDependencies(),
  );
}

void main() {
  testWidgets('test_notice_overlay_property_closed_notices_stay_closed', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1142071);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AppNavigation navigation = await _openRandomSection(
        tester,
        random,
      );
      final int noticeCount = find.byType(AppNoticeCard).evaluate().length;
      expect(noticeCount, greaterThan(0));

      final AppNoticeCard closed = tester.widget(
        find.byType(AppNoticeCard).first,
      );
      closed.onClosed();
      await tester.pump();
      navigation.openSection(
        SectionRoute(pickOne(random, _sectionsWithNotices)),
      );
      await pumpFrames(tester);

      expect(find.byType(AppNoticeCard), findsNWidgets(noticeCount - 1));
      expect(find.text(closed.notice.title), findsNothing);
    }
  });

  testWidgets('test_notice_overlay_property_open_action_shows_its_page', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1142072);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AppNavigation navigation = await _openRandomSection(
        tester,
        random,
      );
      final AppNotice notice = tester
          .widget<AppNoticeCard>(find.byType(AppNoticeCard).first)
          .notice;

      await tapButtonLabelled(tester, notice.actionLabel);
      await pumpFrames(tester);

      expect(navigation.currentRoute, notice.page);
      expect(find.text(notice.actionLabel), findsNothing);
    }
  });
}
