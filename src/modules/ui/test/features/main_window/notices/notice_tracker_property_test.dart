import 'dart:math';

import 'package:agent_orchestration/features/main_window/notices/app_notice.dart';
import 'package:agent_orchestration/features/main_window/notices/notice_tracker.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/repository/device_repository.dart';
import 'package:agent_orchestration/shared/data/rules/device_roles.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/fakes.dart';
import '../../../support/random_inputs.dart';
import '../../../support/server_group_repositories.dart';
import '../../../support/stopping_device_repository.dart';

typedef _TrackedDevices = ({
  StoppingDeviceRepository devices,
  NoticeTracker tracker,
});

final class _NoDevices extends ChangeNotifier implements DeviceRepository {
  @override
  List<Device> listDevices() => const <Device>[];

  @override
  Object? noSuchMethod(Invocation invocation) {
    throw StateError('there is no device to ask about');
  }
}

_TrackedDevices _trackGalleryDevices() {
  final AppDependencies gallery = buildGalleryDependencies();
  final StoppingDeviceRepository devices = StoppingDeviceRepository(
    gallery.deviceRepository,
  );
  final NoticeTracker tracker = NoticeTracker(
    replaceRepositories(gallery, deviceRepository: devices),
  );
  return (devices: devices, tracker: tracker);
}

Set<DeviceId> _listMachinesOut(NoticeTracker tracker) {
  final Set<DeviceId> machinesOut = <DeviceId>{};
  for (final AppNotice notice in tracker.notices) {
    if (notice is RunnerOutNotice) {
      machinesOut.add(notice.runnerId);
    }
    if (notice is MachineOutNotice) {
      machinesOut.add(notice.machineId);
    }
  }
  return machinesOut;
}

void main() {
  test('test_notices_property_follow_every_machine_that_stops', () {
    final Random random = seededRandom(88491);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _TrackedDevices tracked = _trackGalleryDevices();
      final Set<DeviceId> stoppedIds = <DeviceId>{};
      int changeCount = 0;
      tracked.tracker.addListener(() => changeCount += 1);
      expect(_listMachinesOut(tracked.tracker), isEmpty);

      final List<Device> stopOrder = <Device>[...tracked.devices.listDevices()]
        ..shuffle(random);
      for (final Device device in stopOrder) {
        tracked.devices.stop(device.id);
        stoppedIds.add(device.id);

        expect(_listMachinesOut(tracked.tracker), stoppedIds);
        expect(changeCount, stoppedIds.length);
        expect(tracked.tracker.notices.clear, throwsUnsupportedError);
      }
    }
  });

  test('test_notices_property_a_runner_only_device_gets_none', () async {
    final Random random = seededRandom(88492);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _TrackedDevices tracked = _trackGalleryDevices();
      final StoppingDeviceRepository devices = tracked.devices;
      final DeviceId thisDeviceId = devices.currentDevice().id;
      final DeviceRole role = pickOne(random, DeviceRole.values);

      await devices.changeDeviceRole(thisDeviceId, role);
      devices.stop(pickOne(random, devices.listDevices()).id);

      expect(
        tracked.tracker.notices,
        roleShowsOnlyRunnerStatus(role) ? isEmpty : isNotEmpty,
      );
    }
  });

  test('test_notices_property_no_devices_give_no_notices', () {
    final AppDependencies gallery = buildGalleryDependencies();

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _NoDevices devices = _NoDevices();
      final NoticeTracker tracker = NoticeTracker(
        replaceRepositories(gallery, deviceRepository: devices),
      );

      devices.notifyListeners();

      expect(tracker.notices, isEmpty);
      tracker.dispose();
    }
  });

  test('test_notices_property_tell_only_of_an_app_server_that_is_down', () {
    final Random random = seededRandom(88493);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final bool isDown = random.nextBool();
      final NoticeTracker tracker = NoticeTracker(
        isDown
            ? buildDependenciesWithServerDown()
            : buildGalleryDependencies(),
      );

      expect(
        tracker.notices.whereType<AppServerOutNotice>(),
        hasLength(isDown ? 1 : 0),
      );
    }
  });

  test('test_dispose_property_ends_the_following', () {
    final Random random = seededRandom(88494);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _TrackedDevices tracked = _trackGalleryDevices();
      final List<AppNotice> lastNotices = tracked.tracker.notices;

      tracked.tracker.dispose();
      tracked.devices.stop(pickOne(random, tracked.devices.listDevices()).id);

      expect(tracked.tracker.notices, same(lastNotices));
    }
  });
}
