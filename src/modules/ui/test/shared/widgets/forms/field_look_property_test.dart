import 'dart:math';

import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/theme/layout_density.dart';
import 'package:agent_orchestration/shared/widgets/forms/message_field.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter/material.dart';
import 'package:flutter/rendering.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/random_inputs.dart';
import '../../../support/random_width_pages.dart';

const double _touchCodeFieldHeight = 60;
const double _denseCodeFieldHeight = 49;
const double _roundedHeight = 1;

void main() {
  testWidgets('test_message_field_property_the_whole_hint_can_be_read', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(270301);
    final FocusNode focusNode = FocusNode();
    final TextEditingController controller = TextEditingController();
    addTearDown(focusNode.dispose);
    addTearDown(controller.dispose);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final String hint = List<String>.generate(
        12 + random.nextInt(12),
        (int index) => 'word$index',
      ).join(' ');
      await pumpAtRandomWidth(
        tester,
        random,
        child: MessageField.bare(
          controller: controller,
          hintText: hint,
          fieldLabel: 'Message',
          onSend: () {},
          focusNode: focusNode,
        ),
      );

      final RenderParagraph shownHint = tester.renderObject(
        find.descendant(of: find.text(hint), matching: find.byType(RichText)),
      );
      expect(shownHint.didExceedMaxLines, isFalse);
    }
  });

  testWidgets('test_pairing_code_entry_screen_property_code_field_is_as_high_'
      'as_on_the_page', (WidgetTester tester) async {
    final Random random = seededRandom(270302);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final double width = await pumpPageAtRandomWidth(
        tester,
        random,
        route: PairingCodeEntryRoute(pickOne(random, DeviceRole.values)),
      );

      final LayoutDensity density = LayoutDensity.forPlatform(
        defaultTargetPlatform,
      );
      final double expectedHeight = density.isTouch
          ? _touchCodeFieldHeight
          : _denseCodeFieldHeight;
      expect(
        tester.getSize(find.byType(TextField)).height,
        closeTo(expectedHeight, _roundedHeight),
        reason: 'width $width',
      );
    }
  }, variant: onPhoneAndDesktop);
}
