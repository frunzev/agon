import 'dart:math';

import 'package:agent_orchestration/shared/data/models/pairing.dart';

import 'random_repository_addresses.dart';

const String _codeSymbols = '0123456789ABCDEFGHJKMNPQRSTVWXYZ';
const String _hexadecimalDigits = '0123456789abcdef';
const int _codeHalfLength = 5;
const int _peerKeyLength = 64;
const int _largestPort = 65535;

String _randomPairingCode(Random random) {
  final String start = randomCharacters(random, _codeSymbols, _codeHalfLength);
  final String end = randomCharacters(random, _codeSymbols, _codeHalfLength);
  return '$start-$end';
}

String _randomServerAddress(Random random) {
  final String host = randomRepositoryHost(random);
  return switch (random.nextInt(3)) {
    0 => 'https://$host',
    1 => 'http://$host:${1 + random.nextInt(_largestPort)}',
    _ =>
      'peer://${randomCharacters(random, _hexadecimalDigits, _peerKeyLength)}',
  };
}

PairingInvitation randomShownInvitation(Random random) {
  return PairingInvitation(
    code: _randomPairingCode(random),
    serverAddress: _randomServerAddress(random),
  );
}
