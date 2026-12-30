import 'dart:math';

import 'package:agent_orchestration/features/devices/pair_device/route_line.dart';
import 'package:agent_orchestration/features/devices/pair_device/route_line_painter.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/layout_size.dart';
import 'package:agent_orchestration/shared/widgets/forms/select_entry.dart';
import 'package:agent_orchestration/shared/widgets/forms/select_field.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_row_data.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_row_main.dart';
import 'package:agent_orchestration/shared/widgets/lists/responsive_list.dart';
import 'package:agent_orchestration/shared/widgets/status_label.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/light_look.dart';
import '../../support/random_inputs.dart';
import '../../support/shown_text_metrics.dart';
import '../../support/widget_harness.dart';

const List<String> _deviceNames = <String>[
  'air-laptop',
  'mac-studio',
  'gpu-box',
  'office-server',
];
const List<String> _statusTexts = <String>['Done', 'Running', 'Next', 'Fail'];

ResponsiveList _buildPlainList(List<String> statuses) {
  return ResponsiveList.plain(
    rows: <ListRowData>[
      for (final String status in statuses)
        ListRowData(
          main: ListRowMain.monospace(title: 'step $status'),
          end: StatusLabel(text: status, tone: StatusTone.muted),
        ),
    ],
  );
}

void main() {
  testWidgets('test_select_field_property_control_height_follows_layout', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(2601);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final double width = randomWidth(random, least: 320, most: 1600);
      await pumpScrollableAtWidth(
        tester,
        width: width,
        child: SelectField<int>(
          value: 0,
          entries: <SelectEntry<int>>[
            SelectOption<int>(value: 0, label: randomWordPhrase(random)),
          ],
          onChanged: (int _) {},
        ),
      );

      final Size size = tester.getSize(find.byType(SelectField<int>));
      final double controlHeight = AppSizes.controlHeightFor(
        densityMeantByWidth(width),
      );
      expect(size.height, controlHeight, reason: 'width $width');
    }
  });

  testWidgets('test_text_field_property_control_height_follows_layout', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(2602);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final double width = randomWidth(random, least: 320, most: 1600);
      await pumpScrollableAtWidth(
        tester,
        width: width,
        child: TextField(
          decoration: InputDecoration(hintText: randomWordPhrase(random)),
        ),
      );

      final Size size = tester.getSize(find.byType(TextField));
      final double fieldHeight =
          AppSizes.controlHeightFor(densityMeantByWidth(width)) +
          AppSpacing.space1;
      expect(size.height, fieldHeight, reason: 'width $width');
    }
  });

  testWidgets('test_route_line_property_short_names_stay_on_one_line', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(2603);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final String startName = pickOne(random, _deviceNames);
      final String endName = pickOne(random, _deviceNames);
      final double width = randomWidth(random, least: 320, most: 1600);
      await pumpScrollableAtWidth(
        tester,
        width: width,
        child: RouteLine(
          startName: startName,
          endName: endName,
          path: pickOne(random, RoutePath.values),
          badgeLabel: 'Direct · encrypted',
          badgeIcon: AppIconKind.lock,
        ),
      );

      final double singleLineHeight = shownLineHeightAtWidth(
        style: lightTextStyles.small,
        windowWidth: width,
      );
      for (final String name in <String>[startName, endName]) {
        final Finder nodes = find.text(name);
        expect(nodes, findsWidgets);
        for (final Element node in nodes.evaluate()) {
          expect(node.size!.height, singleLineHeight, reason: 'width $width');
        }
      }
    }
  });

  testWidgets('test_responsive_list_property_plain_ends_hug_the_right', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(2604);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final double width = randomWidth(random, least: 320, most: 1600);
      final List<String> statuses = <String>[
        for (int row = 0; row < 1 + random.nextInt(3); row += 1)
          pickOne(random, _statusTexts),
      ];
      await pumpScrollableAtWidth(
        tester,
        width: width,
        child: _buildPlainList(statuses),
      );

      final double endInset = LayoutSize.forWidth(width).isCompact
          ? AppSpacing.space3
          : AppSpacing.space4;
      final Finder labels = find.byType(StatusLabel);
      for (int index = 0; index < statuses.length; index += 1) {
        final Rect rect = tester.getRect(labels.at(index));
        expect(rect.right, closeTo(width - AppBorders.thin - endInset, 0.5));
      }
    }
  });
}
