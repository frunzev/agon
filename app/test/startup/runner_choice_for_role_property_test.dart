import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/bridge/node/runner_settings.dart';
import 'package:agent_orchestration/data/models/device.dart';
import 'package:agent_orchestration/startup/runner_choice_for_role.dart';

const Map<DeviceRole, Type> _runnerForEachRole = <DeviceRole, Type>{
  DeviceRole.client: NoRunner,
  DeviceRole.runner: DetectedRunnerSettings,
  DeviceRole.clientAndRunner: DetectedRunnerSettings,
};

void main() {
  test('test_choose_runner_for_role_property_only_a_client_has_no_runner', () {
    expect(_runnerForEachRole.keys.toSet(), DeviceRole.values.toSet());

    for (final DeviceRole role in DeviceRole.values) {
      final RunnerChoice runner = chooseRunnerForRole(role);

      expect(runner.runtimeType, _runnerForEachRole[role], reason: '$role');
    }
  });

  test('test_choose_runner_for_role_property_an_unknown_role_detects', () {
    final RunnerChoice runner = chooseRunnerForRole(null);

    expect(runner, isA<DetectedRunnerSettings>());
  });
}
