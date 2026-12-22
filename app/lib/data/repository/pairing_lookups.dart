import 'package:agent_orchestration/data/clock.dart';
import 'package:agent_orchestration/data/models/pairing.dart';

mixin PairingLookups {
  Clock get pairingClock;

  PairingSession? get shownSession;

  PairingRequest? get shownRequest;

  PairingSession? findActiveSession() {
    final PairingSession? session = shownSession;
    if (session == null || !session.expiresAt.isAfter(pairingClock.now())) {
      return null;
    }
    return session;
  }

  PairingRequest? findPendingRequest() {
    if (findActiveSession() == null) {
      return null;
    }
    return shownRequest;
  }
}
