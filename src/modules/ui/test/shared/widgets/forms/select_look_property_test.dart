import 'dart:math';

import 'package:agent_orchestration/features/devices/pair_device/tag_input_field.dart';
import 'package:agent_orchestration/shared/icons/app_icon.dart';
import 'package:agent_orchestration/shared/theme/app_colors.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/forms/select_entry.dart';
import 'package:agent_orchestration/shared/widgets/forms/select_look.dart';
import 'package:agent_orchestration/shared/widgets/forms/select_option_tile.dart';
import 'package:agent_orchestration/shared/widgets/monogram.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_color_sets.dart';
import '../../../support/random_inputs.dart';
import '../../../support/random_width_pages.dart';
import '../../../support/widget_harness.dart';

void main() {
  test('test_active_fill_in_property_a_quiet_select_sinks_when_used', () {
    for (final Brightness brightness in Brightness.values) {
      final AppColors colors = appColorsFor(brightness);
      expect(SelectLook.quiet.activeFillIn(colors), colors.sunken);
    }
  });

  testWidgets(
    'test_select_option_tile_property_the_mark_is_as_muted_as_the_name',
    (WidgetTester tester) async {
      final Random random = seededRandom(270322);

      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final bool isEnabled = i.isOdd;
        await pumpAtRandomWidth(
          tester,
          random,
          child: SelectOptionTile<int>(
            option: SelectOption<int>(
              value: 1,
              label: 'Codex',
              leading: const Monogram('CX'),
              isEnabled: isEnabled,
            ),
            isSelected: random.nextBool(),
            onChosen: (SelectOption<int> _) {},
          ),
        );

        final AppColors colors = tester.element(find.byType(Monogram)).colors;
        final Text letters = tester.widget(find.text('CX'));
        expect(letters.style?.color, isEnabled ? colors.ink : colors.inkMuted);
      }
    },
  );

  testWidgets('test_select_option_tile_property_the_check_is_as_large_as_an_'
      'icon', (WidgetTester tester) async {
    final Random random = seededRandom(270324);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final double width = await pumpAtRandomWidth(
        tester,
        random,
        child: SelectOptionTile<int>(
          option: const SelectOption<int>(value: 1, label: 'Codex'),
          isSelected: true,
          onChosen: (SelectOption<int> _) {},
        ),
      );

      final double extent = AppSizes.iconFor(densityMeantByWidth(width));
      expect(
        tester.getSize(find.byType(AppIcon)),
        Size.square(extent),
        reason: 'width $width',
      );
    }
  });

  testWidgets('test_tag_input_field_property_has_the_fill_of_the_page', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(270323);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      await pumpAtRandomWidth(
        tester,
        random,
        child: TagInputField(
          tags: <String>[
            for (int index = 0; index < random.nextInt(4); index += 1)
              'tag$index',
          ],
          suggestions: const <String>[],
          placeholder: 'Add a label',
          onTagAdded: (String _) {},
          onTagRemoved: (String _) {},
        ),
      );

      final Finder field = find.byType(TagInputField);
      final AppColors colors = tester.element(field).colors;
      final Container frame = tester.widget(
        find.descendant(of: field, matching: find.byType(Container)).first,
      );
      final BoxDecoration decoration = frame.decoration! as BoxDecoration;
      expect(decoration.color, colors.raised);
      expect(decoration.border, Border.all(color: colors.lineStrong));
    }
  });
}
