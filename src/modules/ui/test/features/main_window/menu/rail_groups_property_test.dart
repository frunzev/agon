import 'package:agent_orchestration/features/main_window/menu/side_rail.dart';
import 'package:agent_orchestration/features/main_window/menu/stage_frame.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/fakes.dart';

void main() {
  test('test_rail_groups_property_every_page_section_shows_once', () {
    final List<AppSection> shown = <AppSection>[
      for (final RailGroup group in railGroups) ...group.sections,
    ];

    expect(shown, <AppSection>[
      for (final AppSection section in AppSection.values)
        if (section != AppSection.more) section,
    ]);
  });

  testWidgets('test_stage_frame_property_floats_beside_the_rail', (
    WidgetTester tester,
  ) async {
    for (final RailGroup group in railGroups) {
      for (final AppSection section in group.sections) {
        await pumpApp(
          tester,
          size: desktopSize,
          route: SectionRoute(section),
          dependencies: buildGalleryDependencies(),
        );

        final Rect rail = tester.getRect(find.byType(SideRail));
        final Rect stage = tester.getRect(
          find
              .descendant(
                of: find.byType(StageFrame),
                matching: find.byType(Material),
              )
              .first,
        );
        expect(stage.left, rail.right, reason: section.label);
        expect(stage.top, AppSpacing.space2, reason: section.label);
        expect(stage.right, desktopSize.width - AppSpacing.space2);
        expect(stage.bottom, desktopSize.height - AppSpacing.space2);
      }
    }
  });

  testWidgets('test_side_rail_property_shows_each_group_label', (
    WidgetTester tester,
  ) async {
    await pumpApp(
      tester,
      size: desktopSize,
      route: const SectionRoute(AppSection.tasks),
      dependencies: buildGalleryDependencies(),
    );

    for (final RailGroup group in railGroups) {
      final String? label = group.label;
      if (label != null) {
        expect(
          find.descendant(
            of: find.byType(SideRail),
            matching: find.text(label),
          ),
          findsOneWidget,
        );
      }
    }
  });
}
