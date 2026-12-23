import 'dart:math';

import 'package:agent_orchestration/data/models/device.dart';
import 'package:agent_orchestration/data/models/pairing.dart';
import 'package:agent_orchestration/data/node_backed.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import '../fakes/support/pairing_inputs.dart';
import 'support/pairing_repository_harness.dart';
import 'support/simulated_pairing_node.dart';

const String _typePrefix = 'test_simulated_pairing_node';

typedef _RandomDeviceAsk = ({
  NodeBackedPairingRepository repository,
  String deviceName,
  DeviceRole role,
});

_RandomDeviceAsk _openRandomDeviceAsk(Random random) {
  return (
    repository: buildPairingRepository(
      buildPairingNode(),
      MovableClock(pairingStart),
    ),
    deviceName: randomDeviceName(random),
    role: pickOne(random, DeviceRole.values),
  );
}

Future<PairingOutcome> _join(
  NodeBackedPairingRepository repository, {
  required String deviceName,
  required DeviceRole role,
}) {
  return repository.joinWithCode(
    serverAddress: null,
    code: simulatedPairingCode,
    deviceName: deviceName,
    role: role,
  );
}

void _expectAskEchoed(PairingOutcome outcome, _RandomDeviceAsk ask) {
  expect(outcome.deviceName, ask.deviceName);
  expect(outcome.role, ask.role);
}

void main() {
  test(
    '${_typePrefix}_join_with_code_property_echoes_the_asked_device',
    () async {
      final Random random = seededRandom(88601);

      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final _RandomDeviceAsk ask = _openRandomDeviceAsk(random);

        final PairingOutcome outcome = await _join(
          ask.repository,
          deviceName: ask.deviceName,
          role: ask.role,
        );

        _expectAskEchoed(outcome, ask);
        ask.repository.dispose();
      }
    },
  );

  test(
    '${_typePrefix}_read_join_status_property_follows_the_latest_join',
    () async {
      final Random random = seededRandom(88602);

      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final _RandomDeviceAsk ask = _openRandomDeviceAsk(random);
        await _join(
          ask.repository,
          deviceName: ask.deviceName,
          role: ask.role,
        );
        final String laterName = randomDeviceName(random);
        final DeviceRole laterRole = pickOne(random, DeviceRole.values);

        final PairingOutcome outcome = await _join(
          ask.repository,
          deviceName: laterName,
          role: laterRole,
        );

        expect(outcome.deviceName, laterName);
        expect(outcome.role, laterRole);
        ask.repository.dispose();
      }
    },
  );

  test(
    '${_typePrefix}_create_hosted_account_property_echoes_the_role',
    () async {
      final Random random = seededRandom(88603);

      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final _RandomDeviceAsk ask = _openRandomDeviceAsk(random);

        final PairingOutcome outcome = await ask.repository
            .createHostedAccount(
              workspaceName: randomDeviceName(random),
              deviceName: ask.deviceName,
              role: ask.role,
            );

        _expectAskEchoed(outcome, ask);
        ask.repository.dispose();
      }
    },
  );
}
