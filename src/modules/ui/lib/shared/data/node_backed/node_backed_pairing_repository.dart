import 'dart:async';

import 'package:agent_orchestration/shared/bridge/codecs/account_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/catalog_views.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/pairing_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/commands/account_commands.dart';
import 'package:agent_orchestration/shared/bridge/commands/device_commands.dart';
import 'package:agent_orchestration/shared/bridge/commands/pairing_commands.dart';
import 'package:agent_orchestration/shared/bridge/node/node_command_channel.dart';
import 'package:agent_orchestration/shared/data/clock.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/pairing.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';
import 'package:agent_orchestration/shared/data/node_backed/mapping.dart';
import 'package:agent_orchestration/shared/data/repository/pairing_lookups.dart';
import 'package:agent_orchestration/shared/data/repository/pairing_repository.dart';
import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/shared/data/rules/chosen_workspaces.dart';
import 'package:agent_orchestration/shared/data/rules/setup_input_rules.dart';
import 'package:agent_orchestration/shared/data/server_waiting.dart';
import 'package:flutter/foundation.dart';

const String _newerCodeTookOver = 'A newer pairing code took over';

typedef _PendingJoin = ({String code, node.JoiningDevice joining});

final class NodeBackedPairingRepository extends ChangeNotifier
    with PairingLookups
    implements PairingRepository {
  NodeBackedPairingRepository({
    required NodeCommandChannel channel,
    required Clock clock,
    required Duration pollInterval,
  }) : _channel = channel,
       _clock = clock,
       _pollInterval = pollInterval;

  final NodeCommandChannel _channel;
  final Clock _clock;
  final Duration _pollInterval;
  PairingSession? _session;
  String? _sessionCode;
  node.JoiningDevice? _joining;
  PairingRequest? _request;
  Timer? _countdown;
  bool _isReadingRequest = false;
  WaitingJoin? _waitingJoin;
  int _joinTurn = 0;

  @override
  Clock get pairingClock => _clock;

  @override
  PairingSession? get shownSession => _session;

  @override
  PairingRequest? get shownRequest => _request;

  @override
  Future<PairingSession> startPairing() async {
    final node.PairingRequestScreen started = await executeNodeCommand(
      _channel,
      const StartPairingCommand(),
    );
    final PairingSession session = mapPairingSessionFromNode(started);

    _countdown?.cancel();
    _session = session;
    _sessionCode = started.code;
    _joining = null;
    _request = null;
    _countdown = Timer.periodic(_pollInterval, _tickCountdown);
    notifyListeners();
    return session;
  }

  @override
  Future<Device> approvePairing(List<WorkspaceId> workspaces) async {
    requireChosenWorkspace(workspaces);

    final _PendingJoin pending = _requirePendingJoin();
    await executeNodeCommand(
      _channel,
      ApprovePairingCommand(code: pending.code, workspaceIds: workspaces),
    );
    final List<node.DeviceView>? devices = await askUntilServerAnswers(
      () => executeNodeCommand(_channel, const ListDevicesCommand()),
      isUnwanted: () => false,
    );
    final Device device = findJoinedDevice(devices!, pending.joining);

    _closeSessionOfCode(pending.code);
    notifyListeners();
    return device;
  }

  @override
  Future<void> rejectPairing() async {
    final _PendingJoin pending = _requirePendingJoin();
    await executeNodeCommand(
      _channel,
      RejectPairingCommand(code: pending.code),
    );

    _closeSessionOfCode(pending.code);
    notifyListeners();
  }

  @override
  Future<void> cancelPairing() async {
    final String? code = _sessionCode;
    if (code == null || findActiveSession() == null) {
      throw PeopleFacingRefusal(noShowingPairingCode);
    }

    await executeNodeCommand(_channel, CancelPairingCommand(code: code));

    _closeSessionOfCode(code);
    notifyListeners();
  }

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

    _joinTurn += 1;
    _waitingJoin = null;
    final int turn = _joinTurn;
    final node.PendingJoin pending = await executeNodeCommand(
      _channel,
      JoinWithCodeCommand(
        serverAddress: serverAddress,
        code: code,
        deviceName: deviceName,
        role: role,
      ),
    );

    final PairingOutcome? outcome = await _followJoin(pending, turn);
    return outcome ?? (throw PeopleFacingRefusal(_newerCodeTookOver));
  }

  @override
  Future<PairingOutcome?> continueSavedJoin() async {
    _joinTurn += 1;
    final int turn = _joinTurn;
    final node.StatusView status = await executeNodeCommand(
      _channel,
      const StatusCommand(),
    );
    final node.PendingJoin? pending = status.pendingJoin;
    return pending == null ? null : await _followJoin(pending, turn);
  }

  Future<PairingOutcome?> _followJoin(
    node.PendingJoin pending,
    int turn,
  ) async {
    try {
      return await waitForJoinAnswer(
        channel: _channel,
        pending: pending,
        pollInterval: _pollInterval,
        showWaitingJoin: _showWaitingJoin,
        findWaitingJoin: findWaitingJoin,
        isLeft: () => turn != _joinTurn,
      );
    } finally {
      if (turn == _joinTurn) {
        _waitingJoin = null;
        notifyListeners();
      }
    }
  }

  @override
  WaitingJoin? findWaitingJoin() => _waitingJoin;

  @override
  void answerJoinWords(JoinWordsAnswer answer) {
    final WaitingJoin? waitingJoin = _waitingJoin;
    if (waitingJoin == null) {
      throw PeopleFacingRefusal(noWordsToCompare);
    }
    _waitingJoin = waitingJoin.answered(answer);
    notifyListeners();
  }

  @override
  Future<PairingOutcome> createHostedAccount({
    required String workspaceName,
    required String deviceName,
    required DeviceRole role,
  }) {
    return createAccountOnThisComputer(
      channel: _channel,
      workspaceName: workspaceName,
      deviceName: deviceName,
      role: role,
    );
  }

  @override
  void dispose() {
    _closeSession();
    super.dispose();
  }

  void _tickCountdown(Timer timer) {
    final String? code = _sessionCode;
    if (code == null || findActiveSession() == null) {
      timer.cancel();
      notifyListeners();
      return;
    }

    notifyListeners();
    if (_request == null && !_isReadingRequest) {
      _isReadingRequest = true;
      unawaited(_readPairingRequest(code).whenComplete(_finishReadingRequest));
    }
  }

  Future<void> _readPairingRequest(String code) async {
    final node.PairingRequestScreen? screen =
        await readPairingRequestWhileCurrent(
          channel: _channel,
          code: code,
          isCurrentCode: _isCurrentCode,
        );
    final node.JoiningDevice? joining = screen?.joining;
    if (screen == null || joining == null || !_isCurrentCode(code)) {
      return;
    }

    _joining = joining;
    _request = mapPairingRequestFromNode(
      joining,
      codeUsed: screen.displayCode,
    );
    notifyListeners();
  }

  void _finishReadingRequest() {
    _isReadingRequest = false;
  }

  bool _isCurrentCode(String code) => code == _sessionCode;

  _PendingJoin _requirePendingJoin() {
    final String? code = _sessionCode;
    final bool hasExpiredCode = code != null && findActiveSession() == null;
    if (hasExpiredCode) {
      throw PeopleFacingRefusal(noShowingPairingCode);
    }

    final node.JoiningDevice? joining = _joining;
    if (code == null || joining == null) {
      throw PeopleFacingRefusal(noDeviceWaitingToPair);
    }
    return (code: code, joining: joining);
  }

  void _showWaitingJoin(WaitingJoin? waitingJoin) {
    if (waitingJoin == null || _waitingJoin != null) {
      return;
    }
    _waitingJoin = waitingJoin;
    notifyListeners();
  }

  void _closeSessionOfCode(String code) {
    if (_isCurrentCode(code)) {
      _closeSession();
    }
  }

  void _closeSession() {
    _countdown?.cancel();
    _countdown = null;
    _session = null;
    _sessionCode = null;
    _joining = null;
    _request = null;
  }
}
