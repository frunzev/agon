import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/pairing.dart';
import 'package:flutter/foundation.dart';

const String noShowingPairingCode = 'No pairing code is showing';
const String noDeviceWaitingToPair = 'No device is waiting to be paired';
const String noWordsToCompare = 'There are no words to compare yet';

abstract interface class PairingRepository implements Listenable {
  PairingSession? findActiveSession();

  Future<PairingSession> startPairing();

  PairingRequest? findPendingRequest();

  Future<Device> approvePairing(List<WorkspaceId> workspaces);

  Future<void> rejectPairing();

  Future<void> cancelPairing();

  WaitingJoin? findWaitingJoin();

  void answerJoinWords(JoinWordsAnswer answer);

  Future<PairingOutcome> joinWithCode({
    required String? serverAddress,
    required String code,
    required String deviceName,
    required DeviceRole role,
  });

  Future<PairingOutcome?> continueSavedJoin();

  Future<PairingOutcome> createHostedAccount({
    required String workspaceName,
    required String deviceName,
    required DeviceRole role,
  });
}
