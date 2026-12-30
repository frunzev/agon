import 'dart:math';

import 'package:agent_orchestration/features/agents/talk_with_agon/agon_place_select.dart';
import 'package:agent_orchestration/shared/icons/app_icon.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:agent_orchestration/shared/theme/layout_size.dart';
import 'package:agent_orchestration/shared/widgets/context_chip.dart';
import 'package:agent_orchestration/shared/widgets/forms/message_composer_bar.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/gallery/gallery_identifiers.dart';
import '../../../support/random_inputs.dart';
import '../../../support/random_width_pages.dart';

const double _menuIconExtent = 14;
const double _placeHeight = 24;
const double _contextInset = 13;
const double _emptyBoxInset = 17;
const double _tolerance = 0.5;
const double _widestPhone = 420;

typedef _ContextRow = ({Rect bar, Rect chip, Rect place});

_ContextRow _readContextRow(WidgetTester tester) {
  return (
    bar: tester.getRect(find.byType(MessageComposerBar)),
    chip: tester.getRect(find.byType(ContextChip)),
    place: tester.getRect(find.byType(AgonPlaceSelect)),
  );
}

Finder _findIn(Type part, AppIconKind icon) {
  return find.descendant(
    of: find.byType(part),
    matching: find.byWidgetPredicate(
      (Widget widget) => widget is AppIcon && widget.kind == icon,
    ),
  );
}

void main() {
  testWidgets('test_agon_message_box_property_context_row_stands_as_on_the_'
      'page', (WidgetTester tester) async {
    final Random random = seededRandom(270231);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final double width = await pumpPageAtRandomWidth(
        tester,
        random,
        route: const SectionRoute(AppSection.tasks),
      );

      final _ContextRow row = _readContextRow(tester);
      final String reason = 'width $width';
      expect(row.place.height, _placeHeight, reason: reason);
      expect(
        row.chip.left - row.bar.left,
        closeTo(_contextInset, _tolerance),
        reason: reason,
      );
      expect(
        row.chip.top - row.bar.top,
        closeTo(_contextInset, _tolerance),
        reason: reason,
      );
      final bool sharesOneLine = row.place.top < row.chip.bottom;
      if (sharesOneLine) {
        expect(
          row.bar.right - row.place.right,
          closeTo(_contextInset, _tolerance),
          reason: reason,
        );
      }
    }
  });

  testWidgets('test_agon_message_box_property_a_place_in_a_second_line_'
      'stands_at_its_end', (WidgetTester tester) async {
    final Random random = seededRandom(270235);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final double width = await pumpPageAtRandomWidth(
        tester,
        random,
        route: const TaskDetailRoute(GalleryTaskIds.cleanUpBranches),
        most: _widestPhone,
      );

      final _ContextRow row = _readContextRow(tester);
      final Offset insets = Offset(
        row.chip.left - row.bar.left,
        row.bar.right - row.place.right,
      );
      expect(
        row.place.top,
        greaterThanOrEqualTo(row.chip.bottom),
        reason: 'width $width',
      );
      expect(
        insets,
        within(
          distance: _tolerance,
          from: const Offset(_contextInset, _contextInset),
        ),
        reason: 'width $width',
      );
    }
  });

  testWidgets('test_agon_message_box_property_menu_icons_are_as_large_as_on_'
      'the_page', (WidgetTester tester) async {
    final Random random = seededRandom(270232);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      await pumpPageAtRandomWidth(
        tester,
        random,
        route: const SectionRoute(AppSection.tasks),
      );

      for (final Finder icon in <Finder>[
        _findIn(ContextChip, AppIconKind.eye),
        _findIn(AgonPlaceSelect, AppIconKind.panel),
        _findIn(MessageComposerBar, AppIconKind.computer),
      ]) {
        expect(tester.getSize(icon), const Size.square(_menuIconExtent));
      }
    }
  });

  testWidgets('test_agon_place_select_property_a_phone_shows_no_chevron', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(270233);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final double width = await pumpPageAtRandomWidth(
        tester,
        random,
        route: const SectionRoute(AppSection.tasks),
      );

      final bool isPhone = LayoutSize.forWidth(width).isCompact;
      expect(
        _findIn(AgonPlaceSelect, AppIconKind.chevronDown),
        isPhone ? findsNothing : findsOneWidget,
        reason: 'width $width',
      );
    }
  });

  testWidgets('test_chat_composer_property_no_context_takes_no_space', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(270234);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final double width = await pumpPageAtRandomWidth(
        tester,
        random,
        route: const TaskRunRoute(GalleryRunIds.release42),
      );

      final Finder bar = find.byType(MessageComposerBar);
      final Finder field = find.descendant(
        of: bar,
        matching: find.byType(TextField),
      );
      expect(
        tester.getTopLeft(field).dy - tester.getTopLeft(bar).dy,
        closeTo(_emptyBoxInset, _tolerance),
        reason: 'width $width',
      );
    }
  });
}
