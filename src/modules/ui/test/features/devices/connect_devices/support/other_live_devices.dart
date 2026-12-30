import 'dart:math';

import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';

import '../../../../support/random_inputs.dart';

List<Device> listLiveDevices(AppDependencies dependencies) {
  return <Device>[
    for (final Device device in dependencies.deviceRepository.listDevices())
      if (!device.revoked) device,
  ];
}

Device? pickOtherLiveDevice(Random random, AppDependencies dependencies) {
  final Device thisDevice = dependencies.deviceRepository.currentDevice();
  final List<Device> others = <Device>[
    for (final Device device in dependencies.deviceRepository.listDevices())
      if (!device.revoked && device.id != thisDevice.id) device,
  ];
  if (others.isEmpty) {
    return null;
  }
  return pickOne(random, others);
}
