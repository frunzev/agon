import 'dart:math';

import 'package:agent_orchestration/features/devices/pair_device/pairing_invitation.dart';
import 'package:agent_orchestration/features/devices/pair_device/pairing_qr_code.dart';
import 'package:agent_orchestration/shared/data/models/pairing.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/gallery/gallery_moments.dart';
import '../../../support/random_inputs.dart';
import '../../../support/random_shown_invitations.dart';
import '../../../support/screens/refused_action_properties.dart';
import '../../projects/browse_files/files_screen_pumps.dart';
import 'pairing_flow_harness.dart';
import 'scripted_pairing_repository.dart';

const String _copyLabel = 'Copy pairing link';

Future<PairingPage> _showCode(
  WidgetTester tester,
  Random random,
  PairingInvitation invitation,
) {
  return openPairingPage(
    tester,
    size: randomPairingWindow(random),
    route: const PairingCodeRoute(),
    session: PairingSession(
      code: invitation.code,
      serverAddress: invitation.serverAddress,
      expiresAt: galleryNow.add(pairingLifetime),
    ),
    request: null,
  );
}

void _expectSameInvitation(
  PairingInvitation shown,
  PairingInvitation expected,
) {
  expect(shown.code, expected.code);
  expect(shown.serverAddress, expected.serverAddress);
}

void main() {
  testWidgets('test_copy_pairing_link_property_holds_the_shown_code_and_'
      'its_server', (WidgetTester tester) async {
    final Random random = seededRandom(104651);
    final List<Object?> copiedTexts = recordClipboardTexts(tester);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final PairingInvitation invitation = randomShownInvitation(random);
      await _showCode(tester, random, invitation);

      await tapButtonLabelled(tester, _copyLabel);

      final String copiedLink = copiedTexts.last! as String;
      _expectSameInvitation(decodePairingInvitation(copiedLink), invitation);
      expect(tester.takeException(), isNull);
    }
  });

  testWidgets('test_build_code_card_property_the_qr_code_holds_the_server_'
      'of_the_session', (WidgetTester tester) async {
    final Random random = seededRandom(104652);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final PairingInvitation invitation = randomShownInvitation(random);
      await _showCode(tester, random, invitation);

      final PairingQrCode shown = tester.widget(find.byType(PairingQrCode));

      _expectSameInvitation(shown.invitation, invitation);
    }
  });

  testWidgets('test_build_code_card_property_an_expired_code_has_no_link', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(104653);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final PairingPage page = await _showCode(
        tester,
        random,
        randomShownInvitation(random),
      );
      expect(find.text(_copyLabel), findsOneWidget);

      page.pairing.passTime(pairingLifetime);
      await pumpFrames(tester);

      expect(find.text(_copyLabel), findsNothing);
    }
  });
}
