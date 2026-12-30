import 'dart:math';

import 'package:agent_orchestration/features/agents/choose_agent/check_choice_list_field.dart';
import 'package:agent_orchestration/shared/icons/app_icon_painter.dart';
import 'package:agent_orchestration/shared/theme/app_colors.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/forms/choice_list_field.dart';
import 'package:agent_orchestration/shared/widgets/forms/choice_tile_frame.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/random_width_pages.dart';
import '../../../support/widget_harness.dart';
import '../../icons/support/recording_canvas.dart';

const String _title = 'Air laptop';
const String _detail = 'Runs tasks';

Widget _buildRadioTile(Set<int> selected) {
  return ChoiceListField<int>(
    options: const <ChoiceOption<int>>[
      ChoiceOption<int>(value: 1, title: _title, detail: _detail),
    ],
    selected: selected.firstOrNull ?? 0,
    onChanged: (int _) {},
  );
}

Widget _buildCheckTile(Set<int> selected) {
  return CheckChoiceListField<int>(
    options: const <CheckChoiceOption<int>>[
      CheckChoiceOption<int>(
        value: 1,
        title: _title,
        detail: _detail,
        problem: null,
      ),
    ],
    selected: selected,
    onToggled: (int _) {},
  );
}

Finder _findTick() {
  return find.byWidgetPredicate(
    (Widget widget) =>
        widget is CustomPaint && widget.painter is AppIconPainter,
  );
}

Future<void> _expectMarkLook(
  WidgetTester tester, {
  required int seed,
  required Widget Function(Set<int> selected) buildTile,
  required Color Function(AppColors colors) selectedFillIn,
}) async {
  final Random random = seededRandom(seed);

  for (int i = 0; i < widgetPropertyIterations; i += 1) {
    final bool isSelected = i.isEven;
    final double width = await pumpAtRandomWidth(
      tester,
      random,
      child: buildTile(<int>{if (isSelected) 1}),
    );

    final Finder tile = find.byType(ChoiceTileFrame);
    final Finder mark = find
        .descendant(of: tile, matching: find.byType(Container))
        .first;
    final AppColors colors = tester.element(tile).colors;
    final Container shownMark = tester.widget<Container>(mark);
    final BoxDecoration decoration = shownMark.decoration! as BoxDecoration;
    final double extent = AppSizes.iconFor(densityMeantByWidth(width));

    expect(tester.getSize(mark), Size.square(extent), reason: 'width $width');
    expect(
      decoration.color,
      isSelected ? selectedFillIn(colors) : colors.raised,
    );
    expect(
      (decoration.border! as Border).top.width,
      isSelected ? AppBorders.selected : AppBorders.thin,
    );
  }
}

void main() {
  testWidgets('test_choice_list_field_property_an_open_mark_is_filled_and_'
      'thin', (WidgetTester tester) async {
    await _expectMarkLook(
      tester,
      seed: 270371,
      buildTile: _buildRadioTile,
      selectedFillIn: (AppColors colors) => colors.raised,
    );
  });

  testWidgets('test_check_choice_list_field_property_mark_is_as_large_as_an_'
      'icon', (WidgetTester tester) async {
    await _expectMarkLook(
      tester,
      seed: 270372,
      buildTile: _buildCheckTile,
      selectedFillIn: (AppColors colors) => colors.action,
    );
  });

  testWidgets('test_check_choice_list_field_property_a_chosen_tick_is_bold', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(270373);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final double width = await pumpAtRandomWidth(
        tester,
        random,
        child: _buildCheckTile(const <int>{1}),
      );

      final CustomPaint tick = tester.widget<CustomPaint>(_findTick());
      final RecordingCanvas canvas = RecordingCanvas();
      tick.painter!.paint(canvas, tester.getSize(_findTick()));
      expect(
        canvas.paints.single.strokeWidth * canvas.scales.single,
        greaterThanOrEqualTo(AppBorders.selected),
        reason: 'width $width',
      );
    }
  });
}
