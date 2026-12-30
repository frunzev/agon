import 'dart:math';

import 'package:agent_orchestration/features/main_window/menu/rail_link.dart';
import 'package:agent_orchestration/features/main_window/menu/rail_workspace_header.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:agent_orchestration/shared/theme/app_typography.dart';
import 'package:agent_orchestration/shared/theme/layout_size.dart';
import 'package:flutter/painting.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/light_look.dart';
import '../../../support/random_inputs.dart';
import '../../../support/random_width_pages.dart';
import '../../../support/shown_text_metrics.dart';
import '../../../support/widget_harness.dart';

const List<String> _workspaceNames = <String>['acme', 'home', 'work', 'lab'];

void main() {
  testWidgets('test_rail_workspace_header_property_name_has_the_line_of_a_'
      'text', (WidgetTester tester) async {
    final Random random = seededRandom(270241);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final String workspaceName = pickOne(random, _workspaceNames);
      final double width = randomWidth(
        random,
        least: narrowestWidth,
        most: widestWidth,
      );
      await pumpScrollableAtWidth(
        tester,
        width: width,
        child: RailWorkspaceHeader(
          workspaceName: workspaceName,
          deviceName: 'laptop $i',
          onPressed: () {},
        ),
      );

      final double lineHeight = shownLineHeightAtWidth(
        style: lightTextStyles.displayHeading.copyWith(
          height: AppLineHeights.body,
        ),
        windowWidth: width,
      );
      expect(
        tester.getSize(find.text(workspaceName)).height,
        lineHeight,
        reason: 'width $width',
      );
    }
  });

  testWidgets('test_side_rail_property_first_link_follows_the_workspace', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(270242);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final double width = await pumpPageAtRandomWidth(
        tester,
        random,
        route: SectionRoute(pickOne(random, AppSection.values)),
        least: LayoutSize.mediumMinimumWidth,
      );

      final Rect header = tester.getRect(find.byType(RailWorkspaceHeader));
      final Rect firstLink = tester.getRect(find.byType(RailLink).first);
      expect(firstLink.top, header.bottom, reason: 'width $width');
    }
  });
}
