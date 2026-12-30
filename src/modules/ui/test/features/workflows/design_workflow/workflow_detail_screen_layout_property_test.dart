import 'dart:math';

import 'package:agent_orchestration/features/workflows/design_workflow/read_only_workflow_diagram.dart';
import 'package:agent_orchestration/features/workflows/design_workflow/workflow_preview.dart';
import 'package:agent_orchestration/features/workflows/design_workflow/workflow_step_panel.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/theme/layout_size.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/gallery/gallery_identifiers.dart';
import '../../../support/random_inputs.dart';
import '../../../support/random_width_pages.dart';
import '../../../support/widget_harness.dart';

const double _gapBelow = 24;
const double _gapBeside = 32;
const double _panelWidth = 320;
const double _tolerance = 0.5;
const double _widestStackedWindow = LayoutSize.largeMinimumWidth - 1;
const List<AppRoute> _workflowPages = <AppRoute>[
  WorkflowDetailRoute(GalleryWorkflowIds.release),
  WorkflowDetailRoute(GalleryWorkflowIds.featurePipeline),
];

void main() {
  testWidgets('test_workflow_detail_screen_property_a_small_window_stacks_'
      'the_step_below_the_map', (WidgetTester tester) async {
    final Random random = seededRandom(1220801);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final double width = await pumpPageAtRandomWidth(
        tester,
        random,
        route: _workflowPages[i % _workflowPages.length],
        most: _widestStackedWindow,
      );

      final Rect map = tester.getRect(find.byType(WorkflowPreview));
      final Rect panel = tester.getRect(find.byType(WorkflowStepPanel));
      expect(
        panel.top - map.bottom,
        closeTo(_gapBelow, _tolerance),
        reason: 'width $width',
      );
      expect(panel.left, map.left, reason: 'width $width');
      expect(panel.right, map.right, reason: 'width $width');
    }
  });

  testWidgets('test_workflow_detail_screen_property_a_large_window_gives_'
      'the_map_the_rest', (WidgetTester tester) async {
    final Random random = seededRandom(1220802);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final double width = await pumpPageAtRandomWidth(
        tester,
        random,
        route: _workflowPages[i % _workflowPages.length],
        least: LayoutSize.largeMinimumWidth,
      );

      final Rect map = tester.getRect(find.byType(WorkflowPreview));
      final Rect panel = tester.getRect(find.byType(WorkflowStepPanel));
      expect(
        panel.left - map.right,
        closeTo(_gapBeside, _tolerance),
        reason: 'width $width',
      );
      expect(
        panel.width,
        closeTo(_panelWidth, _tolerance),
        reason: 'width $width',
      );
      expect(panel.top, map.top, reason: 'width $width');
    }
  });

  testWidgets('test_workflow_detail_screen_property_resizing_keeps_the_'
      'moved_map', (WidgetTester tester) async {
    final Random random = seededRandom(1220803);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      await pumpPageAtRandomWidth(
        tester,
        random,
        route: _workflowPages[i % _workflowPages.length],
        least: LayoutSize.largeMinimumWidth,
      );
      final Finder map = find.byType(ReadOnlyWorkflowDiagram);
      final State shown = tester.state(map);

      final double narrow = randomWidth(
        random,
        least: narrowestWidth,
        most: _widestStackedWindow,
      );
      useViewSize(tester, Size(narrow, desktopHeight));
      await tester.pump();

      expect(tester.state(map), same(shown), reason: 'width $narrow');
    }
  });
}
