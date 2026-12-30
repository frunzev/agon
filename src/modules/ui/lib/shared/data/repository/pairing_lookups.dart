import 'package:agent_orchestration/shared/data/clock.dart';
import 'package:agent_orchestration/shared/data/models/pairing.dart';
import 'package:agent_orchestration/shared/data/repository/pairing_repository.dart';

mixin PairingLookups implements PairingRepository {
  Clock get pairingClock;

  PairingSession? get shownSession;

  PairingRequest? get shownRequest;

  @override
  PairingSession? findActiveSession() {
    final PairingSession? session = shownSession;
    if (session == null || !session.expiresAt.isAfter(pairingClock.now())) {
      return null;
    }
    return session;
  }

  @override
  PairingRequest? findPendingRequest() {
    if (findActiveSession() == null) {
      return null;
    }
    return shownRequest;
  }
}
