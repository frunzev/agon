import 'dart:math';

import 'package:agent_orchestration/shared/icons/app_icon.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/widgets/forms/select_entry.dart';
import 'package:agent_orchestration/shared/widgets/forms/select_field.dart';
import 'package:agent_orchestration/shared/widgets/forms/select_menu_list.dart';
import 'package:agent_orchestration/shared/widgets/forms/select_menu_placement.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/widget_harness.dart';

const double _windowMargin = 8;
const double _gapBelowButton = 4;
const double _gapAboveButton = 8;
const int _optionCount = 5;
const String _groupLabel = 'Claude Code models';
const Duration _menuTime = Duration(seconds: 1);

typedef _PlacedMenu = ({Size window, Rect anchor, Rect menu});

_PlacedMenu _placeRandomMenu(Random random) {
  final Size window = Size(
    768 + random.nextDouble() * 1200,
    400 + random.nextDouble() * 900,
  );
  final Rect anchor = Rect.fromLTWH(
    random.nextDouble() * (window.width - 100),
    random.nextDouble() * (window.height - 40),
    100,
    32,
  );
  final AnchoredMenuPlacement placement = AnchoredMenuPlacement(
    anchor: anchor,
  );
  final BoxConstraints limits = placement.getConstraintsForChild(
    BoxConstraints.tight(window),
  );
  final Size size = Size(
    limits.minWidth +
        random.nextDouble() * (limits.maxWidth - limits.minWidth),
    random.nextDouble() * limits.maxHeight,
  );

  return (
    window: window,
    anchor: anchor,
    menu: placement.getPositionForChild(window, size) & size,
  );
}

String _labelOf(int value) => 'option $value';

String _detailOf(int value) => 'detail $value';

Finder _findOptionIcon(int value) {
  return find.descendant(
    of: find.ancestor(
      of: find.text(_detailOf(value)),
      matching: find.byType(InkWell),
    ),
    matching: find.byType(AppIcon),
  );
}

SelectField<int> _buildField(
  Random random, {
  required int value,
  required List<SelectEntry<int>> entries,
  required ValueChanged<int> onChanged,
}) {
  return switch (random.nextInt(3)) {
    0 => SelectField<int>(
      value: value,
      entries: entries,
      onChanged: onChanged,
    ),
    1 => SelectField<int>.filter(
      value: value,
      entries: entries,
      onChanged: onChanged,
    ),
    _ => SelectField<int>.quiet(
      menuLabel: 'Number',
      value: value,
      entries: entries,
      onChanged: onChanged,
    ),
  };
}

void main() {
  testWidgets('test_show_select_menu_property_only_enabled_options_choose', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1500501);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final int current = random.nextInt(_optionCount);
      final int tapped = random.nextInt(_optionCount);
      final bool isEnabled = random.nextBool();
      final List<int> reported = <int>[];
      await tester.pumpWidget(const SizedBox.shrink());
      await pumpScrollableAtWidth(
        tester,
        width: randomWidth(random, least: narrowestWidth, most: widestWidth),
        child: _buildField(
          random,
          value: current,
          entries: <SelectEntry<int>>[
            const SelectGroupHeading<int>(_groupLabel),
            for (int value = 0; value < _optionCount; value += 1)
              SelectOption<int>(
                value: value,
                label: _labelOf(value),
                detail: _detailOf(value),
                isEnabled: value != tapped || isEnabled,
              ),
          ],
          onChanged: reported.add,
        ),
      );

      await tester.tap(find.byType(SelectField<int>));
      await tester.pump(_menuTime);
      await tester.pump(_menuTime);
      expect(find.text(_groupLabel), findsOneWidget);
      for (int value = 0; value < _optionCount; value += 1) {
        expect(
          _findOptionIcon(value),
          value == current ? findsOneWidget : findsNothing,
        );
      }
      expect(
        tester.widget<AppIcon>(_findOptionIcon(current)).kind,
        AppIconKind.check,
      );

      await tester.tap(find.text(_detailOf(tapped)));
      await tester.pump(_menuTime);
      await tester.pump(_menuTime);

      expect(reported, <int>[if (isEnabled) tapped]);
      expect(
        find.byType(SelectMenuList<int>),
        isEnabled ? findsNothing : findsOneWidget,
      );
    }
  });

  test('test_anchored_menu_placement_property_stays_inside_the_window', () {
    final Random random = seededRandom(1500502);

    for (int i = 0; i < propertyIterations; i += 1) {
      final (:Size window, :Rect anchor, :Rect menu) = _placeRandomMenu(
        random,
      );

      final Rect safeArea = (Offset.zero & window).deflate(
        _windowMargin - 0.01,
      );
      expect(safeArea.contains(menu.topLeft), isTrue, reason: '$anchor');
      expect(safeArea.contains(menu.bottomRight), isTrue, reason: '$anchor');
      expect(menu.width, greaterThanOrEqualTo(anchor.width));
    }
  });

  test('test_choose_top_property_keeps_its_distance_to_the_button', () {
    final Random random = seededRandom(1500504);

    for (int i = 0; i < propertyIterations; i += 1) {
      final _PlacedMenu placed = _placeRandomMenu(random);
      final double spaceBelow = placed.menu.top - placed.anchor.bottom;
      final double spaceAbove = placed.anchor.top - placed.menu.bottom;

      if (spaceBelow > 0) {
        expect(spaceBelow, moreOrLessEquals(_gapBelowButton));
      } else if (placed.menu.top > _windowMargin) {
        expect(spaceAbove, moreOrLessEquals(_gapAboveButton));
      }
    }
  });

  test('test_bottom_edge_menu_placement_property_fills_the_bottom', () {
    final Random random = seededRandom(1500503);
    const BottomEdgeMenuPlacement placement = BottomEdgeMenuPlacement();

    for (int i = 0; i < propertyIterations; i += 1) {
      final Size window = Size(
        320 + random.nextDouble() * 440,
        200 + random.nextDouble() * 900,
      );
      final BoxConstraints limits = placement.getConstraintsForChild(
        BoxConstraints.tight(window),
      );
      final Size menu = Size(
        limits.maxWidth,
        random.nextDouble() * limits.maxHeight,
      );
      final Rect placed = placement.getPositionForChild(window, menu) & menu;

      expect(placed.width, window.width);
      expect(placed.bottom, closeTo(window.height, 0.01));
      expect(placed.top, greaterThanOrEqualTo(-0.01));
    }
    expect(placement.shouldRelayout(placement), isFalse);
  });
}
