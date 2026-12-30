import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../features/devices/connect_devices/support/random_devices_page.dart';
import '../support/app_harness.dart';
import 'machine_roles_devices_dependencies.dart';
import 'machine_roles_ui_world.dart';

const SectionRoute devicesPage = SectionRoute(AppSection.devices);

Future<void> openDevicesPageOn(
  MachineRolesUiWorld world, {
  required String deviceName,
  required AppRoute page,
}) async {
  final bool isListed = world.listedDevices.any(
    (ListedDevice listed) => listed.name == deviceName,
  );
  if (!isListed) {
    world.listDevice(name: deviceName, role: DeviceRole.client);
  }

  await world.tester.pumpWidget(const SizedBox.shrink());
  await pumpApp(
    world.tester,
    size: phoneSize,
    route: page,
    dependencies: buildDevicesPageDependencies(
      listedDevices: world.listedDevices,
      thisDeviceName: deviceName,
      sinceDevicesWereRead: world.sinceDevicesWereRead,
      replacedDeviceName: world.replacedDeviceName,
    ),
  );
}

Finder findDeviceRow(String sectionTitle, String deviceName) {
  return findSectionRow(sectionTitle, identifyListedDevice(deviceName));
}
