import 'dart:math';

import 'package:agent_orchestration/features/main_window/startup/runner_role_follower.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/rules/device_roles.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../shared/data/fakes/support/device_inputs.dart';
import '../../../support/fakes.dart';
import '../../../support/random_inputs.dart';
import '../../../support/recording_runner_presence.dart';

void main() {
  test('test_start_property_a_new_role_changes_the_presence', () async {
    final Random random = seededRandom(88321);

    for (int i = 0; i < propertyIterations; i += 1) {
      final bool isStartAtLoginChosen = random.nextBool();
      final RecordedRunnerPresence recorded = RecordedRunnerPresence(
        isStartAtLoginChosen: isStartAtLoginChosen,
      );
      final FakeDeviceRepository repository = buildDeviceRepository(
        randomDeviceSeeds(random),
      );
      final DeviceRole firstRole = repository.currentDevice().role;
      final DeviceRole nextRole = pickOne(random, DeviceRole.values);
      RunnerRoleFollower(
        runnerPresence: recorded.presence,
        deviceRepository: repository,
      ).start();

      await repository.changeDeviceRole(deviceTestThisDevice, nextRole);
      await pumpEventQueue();

      if (nextRole == firstRole) {
        expect(recorded.isUntouched, isTrue);
      } else if (roleRunsTasks(nextRole)) {
        expect(recorded.trayPresence.isInTray, isTrue);
        expect(recorded.loginItem.isRegistered, isStartAtLoginChosen);
      } else {
        expect(recorded.trayPresence.calls, <String>[leaveTrayCall]);
        expect(recorded.loginItem.calls, <String>[unregisterCall]);
      }
    }
  });

  test('test_start_property_ends_in_line_with_the_last_role', () async {
    final Random random = seededRandom(88322);

    for (int i = 0; i < propertyIterations; i += 1) {
      final RecordedRunnerPresence recorded = RecordedRunnerPresence(
        isStartAtLoginChosen: true,
      );
      final FakeDeviceRepository repository = buildDeviceRepository(
        randomDeviceSeeds(random),
      );
      RunnerRoleFollower(
        runnerPresence: recorded.presence,
        deviceRepository: repository,
      ).start();

      final List<DeviceRole> roles = <DeviceRole>[...DeviceRole.values]
        ..shuffle(random);
      for (final DeviceRole role in roles) {
        await repository.changeDeviceRole(deviceTestThisDevice, role);
      }
      await pumpEventQueue();

      expect(recorded.isKeptInBackground, roleRunsTasks(roles.last));
    }
  });
}
