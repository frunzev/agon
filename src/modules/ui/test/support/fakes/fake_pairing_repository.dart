import 'package:agent_orchestration/shared/data/clock.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/pairing.dart';
import 'package:agent_orchestration/shared/data/repository/pairing_lookups.dart';
import 'package:agent_orchestration/shared/data/repository/pairing_repository.dart';
import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/shared/data/rules/chosen_workspaces.dart';
import 'package:agent_orchestration/shared/data/rules/setup_input_rules.dart';
import 'package:flutter/foundation.dart';

import '../fakes.dart';
import '../gallery/gallery_workspaces.dart';

const Duration _pairingLifetime = Duration(minutes: 5);
const String _freshPairingCode = '9QX3M-D4F7K';
const List<int> _fakePublicKey = <int>[0];

final class FakePairingRepository extends ChangeNotifier
    with PairingLookups
    implements PairingRepository {
  FakePairingRepository({
    required PairingSession? session,
    required PairingRequest? request,
    required Clock clock,
    required FakeDeviceRepository deviceRepository,
    required PairingOutcome joinOutcome,
  }) : _session = session,
       _request = request,
       _clock = clock,
       _deviceRepository = deviceRepository,
       _joinOutcome = joinOutcome;

  final Clock _clock;
  final FakeDeviceRepository _deviceRepository;
  final PairingOutcome _joinOutcome;
  PairingSession? _session;
  PairingRequest? _request;

  @override
  Clock get pairingClock => _clock;

  @override
  PairingSession? get shownSession => _session;

  @override
  PairingRequest? get shownRequest => _request;

  @override
  Future<PairingSession> startPairing() async {
    final DateTime now = _clock.now();
    final PairingSession session = PairingSession(
      code: _freshPairingCode,
      serverAddress: galleryAppServerStatus.address,
      expiresAt: now.add(_pairingLifetime),
    );

    _session = session;
    _request = null;
    notifyListeners();
    return session;
  }

  @override
  Future<Device> approvePairing(List<WorkspaceId> workspaces) async {
    requireChosenWorkspace(workspaces);

    final PairingRequest request = _requirePendingRequest();
    final Device approver = _deviceRepository.currentDevice();
    final bool isApproverInEvery = workspaces.every(
      approver.workspaces.contains,
    );
    if (!isApproverInEvery) {
      throw PeopleFacingRefusal(
        'This device is not in every chosen workspace',
      );
    }

    final DateTime now = _clock.now();
    final List<WorkspaceId> chosenWorkspaces = workspaces.toSet().toList();
    final Device device = Device(
      id: DeviceId('paired-${request.deviceName}'),
      name: request.deviceName,
      role: request.role,
      kind: DeviceKind.computer,
      keyKind: request.keyKind,
      signingPublicKey: _fakePublicKey,
      sealingPublicKey: _fakePublicKey,
      workspaces: chosenWorkspaces,
      workspacesNamedByServer: chosenWorkspaces,
      pairedAt: now,
      approvedBy: approver.id,
      lastSeen: now,
      revoked: false,
    );

    await _deviceRepository.addPairedDevice(device);
    _closeSession();
    return device;
  }

  @override
  Future<void> rejectPairing() async {
    _requirePendingRequest();
    _closeSession();
  }

  @override
  Future<void> cancelPairing() async {
    if (findActiveSession() == null) {
      throw PeopleFacingRefusal(noShowingPairingCode);
    }
    _closeSession();
  }

  @override
  WaitingJoin? findWaitingJoin() => null;

  @override
  void answerJoinWords(JoinWordsAnswer answer) {
    throw PeopleFacingRefusal(noWordsToCompare);
  }

  @override
  Future<PairingOutcome?> continueSavedJoin() async => null;

  @override
  Future<PairingOutcome> joinWithCode({
    required String? serverAddress,
    required String code,
    required String deviceName,
    required DeviceRole role,
  }) async {
    refuseBadJoinInput(
      serverAddress: serverAddress,
      code: code,
      deviceName: deviceName,
    );

    return PairingOutcome(
      deviceName: deviceName,
      role: role,
      workspaceNames: _joinOutcome.workspaceNames,
      runnerLabels: _joinOutcome.runnerLabels,
      approverName: _joinOutcome.approverName,
    );
  }

  @override
  Future<PairingOutcome> createHostedAccount({
    required String workspaceName,
    required String deviceName,
    required DeviceRole role,
  }) async {
    refuseBadHostedAccountNames(
      workspaceName: workspaceName,
      deviceName: deviceName,
    );

    return PairingOutcome(
      deviceName: deviceName,
      role: role,
      workspaceNames: <String>[workspaceName],
      runnerLabels: _joinOutcome.runnerLabels,
      approverName: null,
    );
  }

  PairingRequest _requirePendingRequest() {
    final bool hasExpiredCode =
        _session != null && findActiveSession() == null;
    if (hasExpiredCode) {
      throw PeopleFacingRefusal(noShowingPairingCode);
    }

    final PairingRequest? request = findPendingRequest();
    if (request == null) {
      throw PeopleFacingRefusal(noDeviceWaitingToPair);
    }
    return request;
  }

  void _closeSession() {
    _session = null;
    _request = null;
    notifyListeners();
  }
}
