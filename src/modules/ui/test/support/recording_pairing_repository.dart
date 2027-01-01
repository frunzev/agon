import 'dart:async';

import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/pairing.dart';
import 'package:agent_orchestration/shared/data/repository/pairing_repository.dart';
import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/shared/data/rules/setup_input_rules.dart';
import 'package:flutter/foundation.dart';

import 'gallery/gallery_pairing.dart';
import 'joining_only_pairing.dart';

typedef HostedAccountRequest = ({
  String workspaceName,
  String deviceName,
  DeviceRole role,
});

final class RecordingPairingRepository extends ChangeNotifier
    with JoiningOnlyPairing
    implements PairingRepository {
  RecordingPairingRepository({required this.hostingProblem});

  final String? hostingProblem;
  String? joinProblem;
  Completer<PairingOutcome?>? interruptedJoin;
  final List<String?> joinServerAddresses = <String?>[];
  final List<HostedAccountRequest> hostedAccountRequests =
      <HostedAccountRequest>[];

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
    joinServerAddresses.add(serverAddress);
    final String? problem = joinProblem;
    if (problem != null) {
      throw PeopleFacingRefusal(problem);
    }
    return PairingOutcome(
      deviceName: deviceName,
      role: role,
      workspaceNames: galleryPairingOutcome.workspaceNames,
      runnerLabels: galleryPairingOutcome.runnerLabels,
      approverName: galleryPairingOutcome.approverName,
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
    hostedAccountRequests.add((
      workspaceName: workspaceName,
      deviceName: deviceName,
      role: role,
    ));
    final String? problem = hostingProblem;
    if (problem != null) {
      throw PeopleFacingRefusal(problem);
    }
    return PairingOutcome(
      deviceName: deviceName,
      role: role,
      workspaceNames: <String>[workspaceName],
      runnerLabels: galleryPairingOutcome.runnerLabels,
      approverName: null,
    );
  }

  @override
  Future<PairingOutcome?> continueSavedJoin() async {
    return await interruptedJoin?.future;
  }

  @override
  WaitingJoin? findWaitingJoin() => null;
}
