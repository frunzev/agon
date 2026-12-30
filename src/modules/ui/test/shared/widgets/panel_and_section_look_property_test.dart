import 'dart:math';

import 'package:agent_orchestration/features/devices/pair_device/fingerprint_words.dart';
import 'package:agent_orchestration/features/devices/pair_device/pairing_qr_code.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/theme/app_typography.dart';
import 'package:agent_orchestration/shared/widgets/app_icon_button.dart';
import 'package:agent_orchestration/shared/widgets/empty_state_frame.dart';
import 'package:agent_orchestration/shared/widgets/headed_panel.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../features/devices/pair_device/pairing_invitation_test.dart'
    show randomInvitation;
import '../../support/light_look.dart';
import '../../support/random_inputs.dart';
import '../../support/random_width_pages.dart';
import '../../support/shown_text_metrics.dart';

const double _compactControl = 40;
const double _panelFrame = 2;
const double _headLine = 1;
const double _wordFrame = 20;
const double _qrCorner = 8;

void main() {
  testWidgets('test_headed_panel_property_head_is_as_high_as_its_button', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(270291);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final double width = await pumpAtRandomWidth(
        tester,
        random,
        child: HeadedPanel(
          icon: pickOne(random, AppIconKind.values),
          title: const Text('Terminal', maxLines: 1),
          actions: <Widget>[
            AppIconButton.panelHead(
              label: 'Close',
              icon: AppIconKind.close,
              onPressed: () {},
            ),
          ],
          body: const SizedBox.shrink(),
        ),
      );

      final String reason = 'width $width';
      expect(
        tester.getSize(find.byType(AppIconButton)),
        const Size.square(_compactControl),
        reason: reason,
      );
      expect(
        tester.getSize(find.byType(HeadedPanel)).height,
        _compactControl + _panelFrame + _headLine,
        reason: reason,
      );
    }
  });

  testWidgets('test_empty_state_frame_property_title_has_the_line_of_a_text', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(270292);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final double width = await pumpAtRandomWidth(
        tester,
        random,
        child: const EmptyStateFrame(title: 'No runner', children: <Widget>[]),
      );

      expect(
        tester.getSize(find.text('No runner')).height,
        shownLineHeightAtWidth(
          style: lightTextStyles.heading.copyWith(height: AppLineHeights.body),
          windowWidth: width,
        ),
        reason: 'width $width',
      );
    }
  });

  testWidgets('test_fingerprint_words_property_boxes_are_as_high_as_on_the_'
      'page', (WidgetTester tester) async {
    final Random random = seededRandom(270293);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final double width = await pumpAtRandomWidth(
        tester,
        random,
        child: const FingerprintWords(
          words: <String>['oak', 'rain', 'sun', 'ash'],
        ),
      );

      final double lineHeight = shownLineHeightAtWidth(
        style: lightTextStyles.heading.copyWith(height: AppLineHeights.body),
        windowWidth: width,
      );
      final Finder box = find.ancestor(
        of: find.text('oak'),
        matching: find.byType(Container),
      );
      expect(
        tester.getSize(box.first).height,
        lineHeight + _wordFrame,
        reason: 'width $width',
      );
    }
  });

  testWidgets('test_pairing_qr_code_property_corners_are_round', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(270294);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      await pumpAtRandomWidth(
        tester,
        random,
        child: PairingQrCode(invitation: randomInvitation(random)),
      );

      final ClipRRect corners = tester.widget(
        find.descendant(
          of: find.byType(PairingQrCode),
          matching: find.byType(ClipRRect),
        ),
      );
      expect(corners.borderRadius, BorderRadius.circular(_qrCorner));
    }
  });
}
