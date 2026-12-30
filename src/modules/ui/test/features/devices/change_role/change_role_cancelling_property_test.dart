import 'dart:math';

import 'package:agent_orchestration/features/devices/change_role/change_device_role_dialog.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/widgets/forms/choice_list_field.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../shared/parts/support/deletion_review_harness.dart';
import '../../../support/random_inputs.dart';
import '../../../support/screens/row_menu_checks.dart';
import '../connect_devices/support/random_devices_page.dart';

List<Device> _listLiveComputers(AppDependencies dependencies) {
  final List<Device> liveDevices = <Device>[
    for (final Device device in dependencies.deviceRepository.listDevices())
      if (!device.revoked) device,
  ];
  return <Device>[
    for (final Device device in listUniquelyTitled(
      liveDevices,
      titleOf: (Device device) => device.name,
    ))
      if (device.kind == DeviceKind.computer) device,
  ];
}

Map<DeviceId, DeviceRole> _readRoles(AppDependencies dependencies) {
  return <DeviceId, DeviceRole>{
    for (final Device device in dependencies.deviceRepository.listDevices())
      device.id: device.role,
  };
}

void main() {
  testWidgets('test_change_role_property_cancelling_keeps_every_role', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(97711);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AppDependencies dependencies = await pumpRandomDevicesPage(
        tester,
        random,
      );
      final List<Device> computers = _listLiveComputers(dependencies);
      if (computers.isEmpty) {
        continue;
      }
      final Device device = pickOne(random, computers);
      final Map<DeviceId, DeviceRole> rolesBefore = _readRoles(dependencies);

      await chooseOnRow(
        tester,
        rowTarget: find.descendant(
          of: findDevicesSection(allDevicesSectionTitle),
          matching: find.text(device.name),
        ),
        label: changeDeviceRoleLabel,
      );
      expect(find.byType(ChangeDeviceRoleDialog), findsOneWidget);
      tester
          .widget<ChoiceListField<DeviceRole>>(
            find.byType(ChoiceListField<DeviceRole>),
          )
          .onChanged(pickOne(random, DeviceRole.values));
      await tester.pump();
      await tapAppButton(tester, 'Cancel');

      expect(find.byType(ChangeDeviceRoleDialog), findsNothing);
      expect(_readRoles(dependencies), rolesBefore);
    }
  });
}
