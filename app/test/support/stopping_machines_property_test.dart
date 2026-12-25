import 'dart:math';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/device.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/workspace.dart';
import 'package:flutter_test/flutter_test.dart';

import 'random_inputs.dart';
import 'stopping_app_server_repository.dart';
import 'stopping_device_repository.dart';

const int _mostStops = 6;

void main() {
  test('test_stop_property_exactly_the_stopped_devices_are_offline', () {
    final Random random = seededRandom(310061);
    final AppDependencies base = buildGalleryDependencies();
    final List<Device> devices = base.deviceRepository.listDevices();

    for (int i = 0; i < propertyIterations; i += 1) {
      final StoppingDeviceRepository repository = StoppingDeviceRepository(
        base.deviceRepository,
      );
      final Set<DeviceId> stopped = <DeviceId>{};
      final int stopCount = random.nextInt(_mostStops);
      int noticeCount = 0;
      repository.addListener(() => noticeCount += 1);

      for (int stop = 0; stop < stopCount; stop += 1) {
        final DeviceId deviceId = pickOne(random, devices).id;
        stopped.add(deviceId);
        repository.stop(deviceId);
      }

      expect(repository.listOfflineDeviceIds(), stopped);
      expect(noticeCount, stopCount);
      repository.dispose();
    }
  });

  test('test_stopAppServer_property_only_the_state_changes', () {
    final Random random = seededRandom(310062);

    for (int i = 0; i < propertyIterations; i += 1) {
      final AppDependencies base = buildGalleryDependencies();
      final AppServerStatus before = base.workspaceRepository
          .findAppServerStatus();
      final StoppingAppServerRepository repository =
          StoppingAppServerRepository(base.workspaceRepository);
      final int stopCount = 1 + random.nextInt(_mostStops);

      for (int stop = 0; stop < stopCount; stop += 1) {
        repository.stopAppServer();
      }

      final AppServerStatus after = repository.findAppServerStatus();
      expect(after.state, AppServerState.unreachable);
      expect(after.address, before.address);
      expect(after.lastConnectedAt, before.lastConnectedAt);
      expect(after.retryInterval, before.retryInterval);
      repository.dispose();
    }
  });
}
