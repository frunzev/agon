import 'dart:math';

import 'package:agent_orchestration/features/main_window/menu/section_link_look.dart';
import 'package:agent_orchestration/shared/theme/app_colors.dart';
import 'package:agent_orchestration/shared/theme/app_typography.dart';
import 'package:agent_orchestration/shared/widgets/selection.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_color_sets.dart';
import '../../../support/random_inputs.dart';

void main() {
  test('test_section_link_look_for_selection_property_only_the_selected_'
      'link_is_current_bold_and_has_an_action_icon', () {
    final Random random = seededRandom(1193301);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Selection selection = pickOne(random, Selection.values);
      final AppColors colors = appColorsFor(
        pickOne(random, Brightness.values),
      );
      final bool isSelected = selection.isSelected;

      final SectionLinkLook look = SectionLinkLook.forSelection(
        selection,
        colors,
      );

      expect(look.isCurrent, isSelected);
      expect(look.iconColor == colors.action, isSelected);
      expect(look.textColor, isSelected ? colors.ink : colors.inkMuted);
      expect(look.fontWeight == AppFontWeights.bold, isSelected);
    }
  });
}
