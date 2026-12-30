import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/rules/device_roles.dart';

import '../support/app_harness.dart';
import '../support/fakes.dart';
import 'machine_roles_ui_world.dart';
import 'paired_computers.dart';

const String _machineDevicePrefix = 'scenario-machine-';
const int _machineSlots = 2;

Runner buildMachineRunner(DeviceId deviceId) {
  return Runner(
    deviceId: deviceId,
    labels: const <String>[],
    slotsTotal: _machineSlots,
    slotsBusy: 0,
    link: RunnerLink.localNetwork,
    online: true,
    acceptingNewRuns: true,
    offers: const <AgentPlace>[defaultAgentPlace],
    allowedHosts: const <String>[],
  );
}

AppDependencies buildPairedMachineDependencies(PairedMachine machine) {
  final AppDependencies base = buildGalleryDependencies();
  final Device approver = base.deviceRepository.currentDevice();
  final WorkspaceId workspaceId = base.workspaceRepository
      .currentWorkspace()
      .id;
  final Device machineDevice = buildPairedComputer(
    id: DeviceId('$_machineDevicePrefix${machine.name}'),
    name: machine.name,
    role: machine.role,
    approvedBy: approver.id,
    workspaceId: workspaceId,
  );

  final FakeDeviceRepository devices = FakeDeviceRepository(
    devices: <Device>[approver, machineDevice],
    currentDeviceId: machineDevice.id,
    peerAddressProblem: null,
    gitlessFolderPaths: const <String>{},
  );
  final FakeRunnerRepository runners = FakeRunnerRepository(
    runners: <Runner>[
      if (roleRunsTasks(machine.role)) buildMachineRunner(machineDevice.id),
    ],
    deviceRepository: devices,
    workspaceRepository: base.workspaceRepository,
    thisDeviceOffers: null,
    thisRunnerProblem: null,
  );

  return replaceRepositories(
    base,
    deviceRepository: devices,
    runnerRepository: runners,
  );
}
