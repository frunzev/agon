import 'dart:math';

import 'package:agent_orchestration/features/devices/pair_device/pairing_invitation.dart';
import 'package:agent_orchestration/shared/data/models/pairing.dart';
import 'package:agent_orchestration/shared/data/rules/setup_input_rules.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';

const List<String> _spacesAround = <String>['', ' ', '  ', '\t', '\n'];
const Set<String> _knownRefusals = <String>{
  'This is not a pairing code',
  'This pairing code needs a newer app',
  'This pairing code is incomplete',
  'This pairing code has a broken server address',
};

PairingInvitation randomInvitation(Random random) {
  String serverAddress = _randomServerAddress(random);
  while (describeServerAddressProblem(serverAddress) != null) {
    serverAddress = _randomServerAddress(random);
  }
  return PairingInvitation(
    code: randomText(random),
    serverAddress: serverAddress,
  );
}

String _randomServerAddress(Random random) {
  return 'https://${randomWordPhrase(random)}${randomText(random)}';
}

String _putSpacesAround(Random random, String text) {
  final String before = pickOne(random, _spacesAround);
  final String after = pickOne(random, _spacesAround);
  return '$before$text$after';
}

String mutateText(Random random, String text) {
  if (text.isEmpty) {
    return randomText(random);
  }
  final int position = random.nextInt(text.length);
  final String replacement = randomText(random);

  return text.replaceRange(position, position + 1, replacement);
}

void main() {
  test('test_encode_pairing_invitation_property_round_trips', () {
    final Random random = seededRandom(9711);

    for (int i = 0; i < propertyIterations; i += 1) {
      final PairingInvitation invitation = randomInvitation(random);
      final PairingInvitation decoded = decodePairingInvitation(
        encodePairingInvitation(invitation),
      );

      expect(decoded.code, invitation.code);
      expect(decoded.serverAddress, invitation.serverAddress);
    }
  });

  test('test_encode_pairing_invitation_property_names_scheme_and_version', () {
    final Random random = seededRandom(9712);

    for (int i = 0; i < propertyIterations; i += 1) {
      final String text = encodePairingInvitation(randomInvitation(random));

      expect(text, startsWith('agent-orchestration:pair?v=1&'));
      expect(text.contains(' '), isFalse);
    }
    expect(
      encodePairingInvitation(
        const PairingInvitation(
          code: '4F7K2-Q9XMD',
          serverAddress: 'https://relay.acme.dev',
        ),
      ),
      'agent-orchestration:pair?v=1&code=4F7K2-Q9XMD'
      '&server=https%3A%2F%2Frelay.acme.dev',
    );
  });

  test('test_decode_pairing_invitation_property_other_versions_fail', () {
    final Random random = seededRandom(9713);

    for (int i = 0; i < propertyIterations; i += 1) {
      final String version = '${2 + random.nextInt(50)}';
      final String text = encodePairingInvitation(randomInvitation(random))
          .replaceFirst('v=1', 'v=$version');

      expect(
        () => decodePairingInvitation(text),
        throwsA(isA<FormatException>()),
      );
    }
  });

  test(
    'test_decode_pairing_invitation_property_spaces_around_are_ignored',
    () {
      final Random random = seededRandom(9715);

      for (int i = 0; i < propertyIterations; i += 1) {
        final PairingInvitation invitation = randomInvitation(random);
        final String link = encodePairingInvitation(invitation);

        final PairingInvitation decoded = decodePairingInvitation(
          _putSpacesAround(random, link),
        );

        expect(decoded.code, invitation.code);
        expect(decoded.serverAddress, invitation.serverAddress);
      }
    },
  );

  test('test_is_pairing_link_property_knows_every_invitation', () {
    final Random random = seededRandom(9716);

    for (int i = 0; i < propertyIterations; i += 1) {
      final String link = encodePairingInvitation(randomInvitation(random));

      expect(isPairingLink(_putSpacesAround(random, link)), isTrue);
    }
  });

  test('test_is_pairing_link_property_other_text_is_no_link', () {
    final Random random = seededRandom(9717);

    for (int i = 0; i < propertyIterations; i += 1) {
      expect(isPairingLink(randomText(random)), isFalse);
      expect(isPairingLink(_randomServerAddress(random)), isFalse);
    }
  });

  test('test_decode_pairing_invitation_fuzz_property_every_refusal_is_'
      'explained', () {
    final Random random = seededRandom(9714);

    for (int i = 0; i < propertyIterations; i += 1) {
      final String valid = encodePairingInvitation(randomInvitation(random));
      final String text = random.nextBool()
          ? randomText(random)
          : mutateText(random, valid);

      try {
        final PairingInvitation decoded = decodePairingInvitation(text);
        expect(decoded.code, isA<String>());
      } on FormatException catch (refusal) {
        expect(_knownRefusals, contains(refusal.message));
      }
    }
  });
}
