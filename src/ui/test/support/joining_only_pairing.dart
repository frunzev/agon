import 'package:agent_orchestration/data/models/device.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/pairing.dart';
import 'package:agent_orchestration/data/repository/pairing_repository.dart';

mixin JoiningOnlyPairing implements PairingRepository {
  @override
  PairingSession? findActiveSession() => null;

  @override
  PairingRequest? findPendingRequest() => null;

  @override
  Future<PairingSession> startPairing() => throw UnimplementedError();

  @override
  Future<Device> approvePairing(List<WorkspaceId> workspaces) {
    throw UnimplementedError();
  }

  @override
  Future<void> rejectPairing() => throw UnimplementedError();

  @override
  Future<void> cancelPairing() => throw UnimplementedError();

  @override
  void answerJoinWords(JoinWordsAnswer answer) => throw UnimplementedError();
}
