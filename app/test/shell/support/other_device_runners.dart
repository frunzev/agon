import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/runner.dart';

List<Runner> listRunnersOnOtherDevices(AppDependencies dependencies) {
  final DeviceId currentDeviceId = dependencies.deviceRepository
      .currentDevice()
      .id;
  return <Runner>[
    for (final Runner runner in dependencies.runnerRepository.listRunners())
      if (runner.deviceId != currentDeviceId) runner,
  ];
}
