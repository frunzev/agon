import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/account_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/pairing_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/workspace_values.dart'
    as node;
import 'package:agent_orchestration/shared/data/models/pairing.dart';
import 'package:agent_orchestration/shared/data/node_backed/mapping.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../bridge/support/random_account_json.dart';

void main() {
  test('test_map_pairing_session_from_node_property_keeps_countdown', () {
    final Random random = seededRandom(9401);
    for (int i = 0; i < propertyIterations; i += 1) {
      final node.PairingRequestScreen screen =
          node.PairingRequestScreen.fromJson(
            randomPairingRequestScreenJson(random),
          );
      final PairingSession session = mapPairingSessionFromNode(screen);
      expect(session.code, screen.displayCode);
      expect(session.serverAddress, screen.serverAddress);
      expect(session.expiresAt, screen.expiresAt);
    }
  });

  test('test_map_pairing_request_from_node_property_keeps_device', () {
    final Random random = seededRandom(9402);
    for (int i = 0; i < propertyIterations; i += 1) {
      final node.JoiningDevice joining = node.JoiningDevice.fromJson(
        randomJoiningDeviceJson(random),
      );
      final String codeUsed = randomText(random);
      final PairingRequest request = mapPairingRequestFromNode(
        joining,
        codeUsed: codeUsed,
      );
      expect(request.deviceName, joining.name);
      expect(request.role, joining.role);
      expect(request.keyKind.name, joining.keyKind.name);
      expect(request.fingerprintWords, joining.fingerprintWords);
      expect(request.codeUsed, codeUsed);
      expect(request.link, isNull);
    }
  });

  test('test_map_pairing_outcome_from_node_property_keeps_account', () {
    final Random random = seededRandom(9403);
    for (int i = 0; i < propertyIterations; i += 1) {
      final node.AccountSummary account = node.AccountSummary.fromJson(
        randomAccountSummaryJson(random),
      );
      final List<String> labels = <String>[randomText(random)];
      final String? approverName = random.nextBool()
          ? null
          : randomText(random);
      final PairingOutcome outcome = mapPairingOutcomeFromNode(
        account,
        runnerLabels: labels,
        approverName: approverName,
      );
      expect(outcome.deviceName, account.device.name);
      expect(outcome.role, account.device.role);
      expect(outcome.workspaceNames, <String>[
        for (final node.Workspace workspace in account.workspaces)
          workspace.name,
      ]);
      expect(outcome.runnerLabels, labels);
      expect(outcome.approverName, approverName);
    }
  });
}
