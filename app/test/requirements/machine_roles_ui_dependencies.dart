import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/gallery/gallery_moments.dart';
import 'package:agent_orchestration/data/models/device.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/data/rules/device_roles.dart';

import '../support/app_harness.dart';
import 'machine_roles_ui_world.dart';

const String _machineDevicePrefix = 'scenario-machine-';
const int _machineSlots = 2;

Device _buildMachineDevice({
  required PairedMachine machine,
  required DeviceId approvedBy,
  required WorkspaceId workspaceId,
}) {
  return Device(
    id: DeviceId('$_machineDevicePrefix${machine.name}'),
    name: machine.name,
    role: machine.role,
    kind: DeviceKind.computer,
    keyKind: HardwareKeyKind.secureEnclave,
    signingPublicKey: const <int>[],
    sealingPublicKey: const <int>[],
    workspaces: <WorkspaceId>[workspaceId],
    pairedAt: galleryNow,
    approvedBy: approvedBy,
    lastSeen: galleryNow,
    revoked: false,
  );
}

Runner _buildMachineRunner(DeviceId deviceId) {
  return Runner(
    deviceId: deviceId,
    labels: const <String>[],
    slotsTotal: _machineSlots,
    slotsBusy: 0,
    link: RunnerLink.direct,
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
  final Device machineDevice = _buildMachineDevice(
    machine: machine,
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
      if (roleRunsTasks(machine.role)) _buildMachineRunner(machineDevice.id),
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
