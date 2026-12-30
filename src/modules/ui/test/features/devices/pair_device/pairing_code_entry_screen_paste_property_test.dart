import 'dart:math';

import 'package:agent_orchestration/features/devices/pair_device/pairing_invitation.dart';
import 'package:agent_orchestration/shared/data/models/pairing.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/form_finders.dart';
import '../../../support/random_inputs.dart';
import '../../../support/random_shown_invitations.dart';
import 'pairing_code_entry_probe.dart';

const String _incompleteProblem = 'This pairing code is incomplete';
const List<String> _spacesAround = <String>['', ' ', '  ', '\t'];
const List<String> _linkFields = <String>['code', 'server'];

Future<PairingCodeEntryProbe> _pumpWithText(
  WidgetTester tester,
  Random random,
  String text,
) async {
  final PairingCodeEntryProbe probe = randomPairingCodeEntryProbe(random);
  await pumpPairingCodeEntry(tester, random, probe);
  await enterFieldText(tester, label: pairingCodeLabel, text: text);
  return probe;
}

String _readCode(WidgetTester tester) {
  final TextField field = tester.widget(findFieldInput(pairingCodeLabel));
  return field.controller!.text;
}

Future<void> _tapPair(WidgetTester tester, PairingCodeEntryProbe probe) async {
  await tapVisible(tester, findPairingButton(probe.pairLabel));
  await tester.pump();
}

String _putSpacesAround(Random random, String text) {
  final String before = pickOne(random, _spacesAround);
  final String after = pickOne(random, _spacesAround);
  return '$before$text$after';
}

String _leaveOutOneField(Random random, PairingInvitation invitation) {
  final Uri link = Uri.parse(encodePairingInvitation(invitation));
  final Map<String, String> fields = Map<String, String>.of(
    link.queryParameters,
  )..remove(pickOne(random, _linkFields));
  return link.replace(queryParameters: fields).toString();
}

void main() {
  testWidgets('test_read_entered_text_property_a_pasted_link_names_code_and_'
      'server', (WidgetTester tester) async {
    final Random random = seededRandom(111101);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final PairingInvitation invitation = randomShownInvitation(random);
      final String link = encodePairingInvitation(invitation);
      final PairingCodeEntryProbe probe = await _pumpWithText(
        tester,
        random,
        _putSpacesAround(random, link),
      );
      expect(_readCode(tester), invitation.code);

      await _tapPair(tester, probe);

      expect(tester.takeException(), isNull);
      expect(probe.repository.joinedCodes, <String>[invitation.code]);
      expect(probe.repository.joinedServerAddresses, <String?>[
        invitation.serverAddress,
      ]);
    }
  });

  testWidgets('test_read_entered_text_property_another_code_forgets_the_'
      'server_of_the_link', (WidgetTester tester) async {
    final Random random = seededRandom(111102);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final PairingCodeEntryProbe probe = await _pumpWithText(
        tester,
        random,
        encodePairingInvitation(randomShownInvitation(random)),
      );
      final String typedCode = randomValidPairingCode(random);
      await enterFieldText(tester, label: pairingCodeLabel, text: typedCode);

      await _tapPair(tester, probe);

      expect(probe.repository.joinedCodes, <String>[typedCode]);
      expect(probe.repository.joinedServerAddresses, <String?>[null]);
    }
  });

  testWidgets('test_read_entered_text_property_a_cut_link_is_explained_and_'
      'never_sent', (WidgetTester tester) async {
    final Random random = seededRandom(111103);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final PairingCodeEntryProbe probe = await _pumpWithText(
        tester,
        random,
        _leaveOutOneField(random, randomShownInvitation(random)),
      );

      expect(
        findFieldText(pairingCodeLabel, _incompleteProblem),
        findsOneWidget,
      );
      expect(_readCode(tester), isEmpty);

      await _tapPair(tester, probe);
      expect(probe.repository.joinedCodes, isEmpty);
    }
  });
}
