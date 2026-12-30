import 'dart:math';

import 'package:agent_orchestration/shared/data/clock.dart';
import 'package:agent_orchestration/shared/data/models/pairing.dart';
import 'package:agent_orchestration/shared/data/repository/pairing_lookups.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/fixed_clock.dart';
import '../../../support/gallery/gallery_pairing.dart';
import '../../../support/random_inputs.dart';

const int _largestOffsetSeconds = 600;

final class _ShownPairing extends Fake with PairingLookups {
  _ShownPairing({
    required this.pairingClock,
    required this.shownSession,
    required this.shownRequest,
  });

  @override
  final Clock pairingClock;

  @override
  final PairingSession? shownSession;

  @override
  final PairingRequest? shownRequest;
}

PairingSession? _randomSession(Random random, DateTime now) {
  if (random.nextInt(4) == 0) {
    return null;
  }

  final int offsetSeconds =
      random.nextInt(_largestOffsetSeconds * 2) - _largestOffsetSeconds;
  return PairingSession(
    code: randomText(random),
    serverAddress: randomText(random),
    expiresAt: now.add(Duration(seconds: offsetSeconds)),
  );
}

_ShownPairing _randomShownPairing(Random random) {
  final DateTime now = randomUtcMoment(random);
  return _ShownPairing(
    pairingClock: FixedClock(now),
    shownSession: _randomSession(random, now),
    shownRequest: random.nextBool() ? galleryPairingRequest : null,
  );
}

bool _isUnexpired(_ShownPairing pairing) {
  final PairingSession? session = pairing.shownSession;
  if (session == null) {
    return false;
  }
  return session.expiresAt.isAfter(pairing.pairingClock.now());
}

void main() {
  test('test_find_active_session_property_hides_expired_sessions', () {
    final Random random = seededRandom(9313);

    for (int i = 0; i < propertyIterations; i += 1) {
      final _ShownPairing pairing = _randomShownPairing(random);

      final PairingSession? active = pairing.findActiveSession();

      if (_isUnexpired(pairing)) {
        expect(active, same(pairing.shownSession));
      } else {
        expect(active, isNull);
      }
    }
  });

  test('test_find_pending_request_property_shows_it_while_session_lives', () {
    final Random random = seededRandom(9314);

    for (int i = 0; i < propertyIterations; i += 1) {
      final _ShownPairing pairing = _randomShownPairing(random);

      final PairingRequest? pending = pairing.findPendingRequest();

      if (_isUnexpired(pairing)) {
        expect(pending, same(pairing.shownRequest));
      } else {
        expect(pending, isNull);
      }
    }
  });
}
