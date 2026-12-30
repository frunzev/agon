import 'dart:math';

import 'package:agent_orchestration/features/agents/edit_skills/skill_history_section.dart';
import 'package:agent_orchestration/features/tasks/run_task/run_failure_banner.dart';
import 'package:agent_orchestration/features/tasks/run_task/run_header.dart';
import 'package:agent_orchestration/features/workflows/design_workflow/workflow_step_panel.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:agent_orchestration/shared/theme/app_typography.dart';
import 'package:agent_orchestration/shared/theme/layout_size.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_group.dart';
import 'package:agent_orchestration/shared/widgets/split_layout.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/gallery/gallery_identifiers.dart';
import '../../../support/random_inputs.dart';
import '../../../support/random_width_pages.dart';

const double _splitGap = 32;
const double _runGap = 16;
const double _stepPanelGap = 16;
const double _stepPanelWidth = 320;
const double _tolerance = 0.5;

void main() {
  testWidgets('test_list_group_property_groups_of_a_page_share_no_extra_gap', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(270251);
    const List<AppRoute> pages = <AppRoute>[
      SectionRoute(AppSection.tasks),
      ProjectRulesRoute(GalleryProjectIds.acmeApp),
    ];

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AppRoute page = pages[i % pages.length];
      final double width = await pumpPageAtRandomWidth(
        tester,
        random,
        route: page,
      );

      final Finder groups = find.byType(ListGroup);
      final int groupCount = groups.evaluate().length;
      expect(groupCount, greaterThan(1));
      for (int index = 1; index < groupCount; index += 1) {
        final Rect earlier = tester.getRect(groups.at(index - 1));
        final Rect later = tester.getRect(groups.at(index));
        expect(
          later.top,
          closeTo(earlier.bottom, _tolerance),
          reason: '$page width $width',
        );
      }
    }
  });

  testWidgets('test_skill_detail_screen_property_history_stands_one_split_'
      'gap_below', (WidgetTester tester) async {
    final Random random = seededRandom(270252);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final double width = await pumpPageAtRandomWidth(
        tester,
        random,
        route: const SkillDetailRoute(GallerySkillIds.iosRelease),
      );

      final Rect facts = tester.getRect(find.byType(SplitLayout).first);
      final Rect history = tester.getRect(find.byType(SkillHistorySection));
      expect(
        history.top - facts.bottom,
        closeTo(_splitGap, _tolerance),
        reason: 'width $width',
      );
    }
  });

  testWidgets('test_run_chat_layout_property_failure_stands_one_run_gap_'
      'below', (WidgetTester tester) async {
    final Random random = seededRandom(270253);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final double width = await pumpPageAtRandomWidth(
        tester,
        random,
        route: const TaskRunRoute(GalleryRunIds.release41),
      );

      final Rect header = tester.getRect(find.byType(RunHeader));
      final Rect failure = tester.getRect(find.byType(RunFailureBanner));
      expect(
        failure.top - header.bottom,
        closeTo(_runGap, _tolerance),
        reason: 'width $width',
      );
    }
  });

  testWidgets('test_workflow_step_panel_property_stands_as_on_the_page', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(270254);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final double width = await pumpPageAtRandomWidth(
        tester,
        random,
        route: const WorkflowDetailRoute(GalleryWorkflowIds.featurePipeline),
        least: LayoutSize.largeMinimumWidth,
      );

      final Finder panel = find.byType(WorkflowStepPanel);
      final WorkflowStepPanel shown = tester.widget(panel);
      final Rect name = tester.getRect(
        find.descendant(of: panel, matching: find.text(shown.step.name)),
      );
      final Rect task = tester.getRect(find.text(shown.step.task));
      final RichText hint = tester.widget(
        find.descendant(
          of: find.text(stepChangeHint),
          matching: find.byType(RichText),
        ),
      );
      final String reason = 'width $width';
      expect(tester.getSize(panel).width, _stepPanelWidth, reason: reason);
      expect(
        task.top - name.bottom,
        closeTo(_stepPanelGap, _tolerance),
        reason: reason,
      );
      expect(hint.text.style?.fontSize, AppFontSizes.small, reason: reason);
    }
  });
}
