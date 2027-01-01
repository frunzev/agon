import 'dart:async';

import 'package:agent_orchestration/shared/data/clock.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/pairing.dart';
import 'package:agent_orchestration/shared/data/repository/pairing_repository.dart';
import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/shared/data/rules/setup_input_rules.dart';
import 'package:flutter/foundation.dart';

import '../support/fakes.dart';
import '../support/gallery/gallery_pairing.dart';

const Duration _linkedPairingLifetime = Duration(minutes: 5);
const List<String> _linkedFingerprintWords = <String>[
  'maple',
  'orbit',
  'amber',
  'fountain',
];
const List<int> _linkedPublicKey = <int>[0];
const String _unknownCodeRefusal = 'That pairing code is not showing';
final RegExp _codeSeparators = RegExp(r'[\s-]');

String _normalizeCode(String code) {
  return code.replaceAll(_codeSeparators, '').toUpperCase();
}

final class LinkedPairing {
  LinkedPairing({
    required this.clock,
    required this.approverDevices,
    required this.shownCode,
  });

  final Clock clock;
  final FakeDeviceRepository approverDevices;
  final String shownCode;
  late final ApprovingPairing approving = ApprovingPairing(this);
  late final JoiningPairing joining = JoiningPairing(this);
  PairingSession? session;
  PairingRequest? request;
  JoinWordsAnswer? wordsAnswer;
  Completer<PairingOutcome>? _waitingJoin;
  PairingOutcome? _approvedJoin;
  PairingOutcome? finishedJoin;

  PairingSession openSession() {
    final DateTime now = clock.now();
    final PairingSession opened = PairingSession(
      code: shownCode,
      serverAddress: galleryPairingSession.serverAddress,
      expiresAt: now.add(_linkedPairingLifetime),
    );
    session = opened;
    request = null;
    approving.tellListeners();
    return opened;
  }

  Future<PairingOutcome> askToJoin(PairingRequest arriving) {
    final PairingSession? open = session;
    final bool matches =
        open != null &&
        _normalizeCode(open.code) == _normalizeCode(arriving.codeUsed);
    if (!matches) {
      throw PeopleFacingRefusal(_unknownCodeRefusal);
    }
    final Completer<PairingOutcome> waiting = Completer<PairingOutcome>();
    _waitingJoin = waiting;
    request = arriving;
    approving.tellListeners();
    joining.tellListeners();
    return waiting.future;
  }

  Future<Device> approve(List<WorkspaceId> workspaces) async {
    final PairingRequest? pending = request;
    if (pending == null || workspaces.isEmpty) {
      throw PeopleFacingRefusal(noDeviceWaitingToPair);
    }
    final Device approver = approverDevices.currentDevice();
    final DateTime now = clock.now();
    final Device paired = await approverDevices.addPairedDevice(
      Device(
        id: DeviceId('linked-${pending.deviceName}'),
        name: pending.deviceName,
        role: pending.role,
        kind: DeviceKind.computer,
        keyKind: pending.keyKind,
        signingPublicKey: _linkedPublicKey,
        sealingPublicKey: _linkedPublicKey,
        workspaces: workspaces,
        workspacesNamedByServer: workspaces,
        pairedAt: now,
        approvedBy: approver.id,
        lastSeen: now,
        revoked: false,
      ),
    );
    final PairingOutcome outcome = PairingOutcome(
      deviceName: paired.name,
      role: paired.role,
      workspaceNames: const <String>[],
      runnerLabels: const <String>[],
      approverName: approver.name,
    );
    _approvedJoin = outcome;
    _finishConfirmedJoin();
    close();
    return paired;
  }

  WaitingJoin? findWaitingJoin() {
    final PairingRequest? pending = request;
    if (pending == null) {
      return null;
    }
    return WaitingJoin(
      code: pending.codeUsed,
      fingerprintWords: pending.fingerprintWords,
      wordsAnswer: wordsAnswer,
    );
  }

  void answerWords(JoinWordsAnswer answer) {
    wordsAnswer = answer;
    joining.tellListeners();
    _finishConfirmedJoin();
  }

  void _finishConfirmedJoin() {
    final PairingOutcome? approved = _approvedJoin;
    if (approved == null || wordsAnswer != JoinWordsAnswer.match) {
      return;
    }
    finishedJoin = approved;
    _waitingJoin?.complete(approved);
  }

  void close() {
    session = null;
    request = null;
    approving.tellListeners();
    joining.tellListeners();
  }

  PairingRequest describeRequest({
    required String code,
    required String deviceName,
    required DeviceRole role,
  }) {
    return PairingRequest(
      deviceName: deviceName,
      role: role,
      keyKind: HardwareKeyKind.secureEnclave,
      codeUsed: code,
      fingerprintWords: _linkedFingerprintWords,
      link: null,
      replacedDeviceName: null,
    );
  }
}

final class ApprovingPairing extends ChangeNotifier
    implements PairingRepository {
  ApprovingPairing(this._linked);

  final LinkedPairing _linked;

  void tellListeners() => notifyListeners();

  @override
  PairingSession? findActiveSession() => _linked.session;

  @override
  Future<PairingSession> startPairing() async => _linked.openSession();

  @override
  PairingRequest? findPendingRequest() => _linked.request;

  @override
  Future<Device> approvePairing(List<WorkspaceId> workspaces) {
    return _linked.approve(workspaces);
  }

  @override
  Future<void> rejectPairing() async => _linked.close();

  @override
  Future<void> cancelPairing() async => _linked.close();

  @override
  WaitingJoin? findWaitingJoin() => null;

  @override
  void answerJoinWords(JoinWordsAnswer answer) {
    throw UnsupportedError('the approving device compares on its own page');
  }

  @override
  Future<PairingOutcome?> continueSavedJoin() async => null;

  @override
  Future<PairingOutcome> joinWithCode({
    required String? serverAddress,
    required String code,
    required String deviceName,
    required DeviceRole role,
  }) {
    throw UnsupportedError('the approving device does not join');
  }

  @override
  Future<PairingOutcome> createHostedAccount({
    required String workspaceName,
    required String deviceName,
    required DeviceRole role,
  }) {
    throw UnsupportedError('the approving device makes no account');
  }
}

final class JoiningPairing extends ChangeNotifier
    implements PairingRepository {
  JoiningPairing(this._linked);

  final LinkedPairing _linked;

  void tellListeners() => notifyListeners();

  @override
  PairingSession? findActiveSession() => null;

  @override
  Future<PairingSession> startPairing() {
    throw UnsupportedError('the joining device shows no code');
  }

  @override
  PairingRequest? findPendingRequest() => null;

  @override
  Future<Device> approvePairing(List<WorkspaceId> workspaces) {
    throw UnsupportedError('the joining device approves nothing');
  }

  @override
  Future<void> rejectPairing() {
    throw UnsupportedError('the joining device rejects nothing');
  }

  @override
  Future<void> cancelPairing() {
    throw UnsupportedError('the joining device shows no code');
  }

  @override
  WaitingJoin? findWaitingJoin() => _linked.findWaitingJoin();

  @override
  void answerJoinWords(JoinWordsAnswer answer) => _linked.answerWords(answer);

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
    final PairingRequest arriving = _linked.describeRequest(
      code: code,
      deviceName: deviceName,
      role: role,
    );
    return await _linked.askToJoin(arriving);
  }

  @override
  Future<PairingOutcome> createHostedAccount({
    required String workspaceName,
    required String deviceName,
    required DeviceRole role,
  }) {
    throw UnsupportedError('the joining device makes no account');
  }
}
