import 'package:agent_orchestration/features/main_window/startup/set_up_again_button.dart';
import 'package:agent_orchestration/shared/bridge/codecs/account_values.dart'
    as node;
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../features/main_window/startup/support/failing_startup_gate.dart';
import 'support/hosting_device.dart';
import 'support/hosting_device_gate.dart';
import 'support/real_stack.dart';
import 'support/stack_waiting.dart';

const String _damagedRecordText = '{"port": "not a port"';
const String _serverRecordName = 'app-server.json';
const String _damagedServerRecordText = '{"server_address": "not an address"}';
const String _serverGroupRecordName = 'server-group.json';
const String _accountRecordName = 'account.json';
const String _damagedJsonText = '{"damaged": ';
const String _damagedHostedProblem =
    'the saved hosted server record is damaged';
const String _invalidServerProblemStart = 'the server address not an address';
const String _damagedGroupProblem = 'the saved server group record is damaged';
const String _damagedAccountProblem = 'the saved account record is damaged';

Future<node.StatusView> _openGateOverDamagedRecord(
  WidgetTester tester,
  HostingDevice device,
) async {
  await openHostingProblemGate(tester, device);
  final node.StatusView damaged = await askNode(tester, device.readStatus);
  expect(damaged.hostingProblemKind, node.HostingProblemKind.recordDamaged);
  return damaged;
}

Future<node.StatusView> _setUpAgainAndReadStatus(
  WidgetTester tester,
  HostingDevice device,
) async {
  expect(find.text(setUpDeviceAgainLabel), findsOneWidget);
  await tapStartupChoice(tester, setUpDeviceAgainLabel);
  await tapStartupChoice(tester, deleteDeviceDataLabel);
  await waitUntilShown(tester, find.text(firstRunChoice));
  final node.StatusView status = await askNode(tester, device.readStatus);
  return status;
}

void main() {
  final bool isStackMissing = findRealStackSkipReason() != null;

  testWidgets(
    'test_set_up_again_property_a_damaged_record_is_forgotten_with_the_device',
    (WidgetTester tester) async {
      final HostingDevice device = await askNode(tester, hostAndStop);
      device.hostedRecord.writeAsStringSync(_damagedRecordText);

      final node.StatusView damaged = await _openGateOverDamagedRecord(
        tester,
        device,
      );
      expect(damaged.hostingProblem, _damagedHostedProblem);

      final node.StatusView status = await _setUpAgainAndReadStatus(
        tester,
        device,
      );
      expect(status.account, isNull);
      expect(status.hostingProblem, isNull);
      expect(status.hostingProblemKind, isNull);
      expect(status.hostedServerAddress, isNull);
      expect(device.hostedRecord.existsSync(), isFalse);
      await closeHostingDevice(tester, device);
    },
    skip: isStackMissing,
    timeout: realStackTimeout,
    variant: TargetPlatformVariant.only(TargetPlatform.macOS),
  );

  for (final (
        String label,
        String recordName,
        String damagedText,
        String problemStart,
      )
      in <(String, String, String, String)>[
        (
          'server',
          _serverRecordName,
          _damagedServerRecordText,
          _invalidServerProblemStart,
        ),
        (
          'server_group',
          _serverGroupRecordName,
          _damagedJsonText,
          _damagedGroupProblem,
        ),
        (
          'account',
          _accountRecordName,
          _damagedJsonText,
          _damagedAccountProblem,
        ),
      ]) {
    testWidgets(
      'test_set_up_again_property_a_damaged_${label}_record_is_forgotten',
      (WidgetTester tester) async {
        final HostingDevice device = await askNode(tester, hostAndStop);
        device.deviceRecord(recordName).writeAsStringSync(damagedText);

        final node.StatusView damaged = await _openGateOverDamagedRecord(
          tester,
          device,
        );
        expect(damaged.hostingProblem, startsWith(problemStart));

        final node.StatusView status = await _setUpAgainAndReadStatus(
          tester,
          device,
        );
        expect(status.account, isNull);
        expect(status.hostingProblem, isNull);
        expect(status.serverAddress, isNull);
        expect(device.deviceRecord(recordName).existsSync(), isFalse);
        await closeHostingDevice(tester, device);
      },
      skip: isStackMissing,
      timeout: realStackTimeout,
      variant: TargetPlatformVariant.only(TargetPlatform.macOS),
    );
  }
}
