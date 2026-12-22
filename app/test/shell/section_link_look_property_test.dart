import 'dart:math';

import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/shell/section_link_look.dart';
import 'package:agent_orchestration/theme/app_colors.dart';
import 'package:agent_orchestration/widgets/selection.dart';

import '../support/random_inputs.dart';

void main() {
  test('test_section_link_look_for_selection_property_only_the_selected_'
      'link_is_current_bold_and_in_the_action_colour', () {
    final Random random = seededRandom(1193301);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Selection selection = pickOne(random, Selection.values);
      final bool isSelected = selection.isSelected;

      final SectionLinkLook look = SectionLinkLook.forSelection(selection);

      expect(look.isCurrent, isSelected);
      expect(look.color == AppColors.action, isSelected);
      expect(look.fontWeight == FontWeight.w700, isSelected);
    }
  });
}
