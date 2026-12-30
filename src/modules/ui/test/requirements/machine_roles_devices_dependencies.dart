import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/pairing.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';

import '../shared/data/node_backed/support/unloaded_workspace_repositories.dart';
import '../support/app_harness.dart';
import '../support/fakes.dart';
import '../support/gallery/gallery_moments.dart';
import '../support/gallery/gallery_pairing.dart';
import 'machine_roles_ui_world.dart';

DeviceId identifyListedDevice(String name) => DeviceId('listed-$name');

List<WorkspaceId> _identifyWorkspacesOf(
  ListedDevice listed,
  List<Workspace> workspaces,
) {
  return <WorkspaceId>[
    for (final Workspace workspace in workspaces)
      if (listed.workspaceNames.contains(workspace.name)) workspace.id,
  ];
}

Device _buildDevice(
  ListedDevice listed, {
  required List<Workspace> workspaces,
  required List<Workspace> openedHere,
  required DateTime lastSeen,
}) {
  return Device(
    id: identifyListedDevice(listed.name),
    name: listed.name,
    role: listed.role,
    kind: DeviceKind.computer,
    keyKind: HardwareKeyKind.secureEnclave,
    signingPublicKey: const <int>[],
    sealingPublicKey: const <int>[],
    workspaces: _identifyWorkspacesOf(listed, openedHere),
    workspacesNamedByServer: _identifyWorkspacesOf(listed, workspaces),
    pairedAt: galleryNow,
    approvedBy: null,
    lastSeen: lastSeen,
    revoked: false,
  );
}

Runner _buildRunner(String name, BusySlots slots) {
  return Runner(
    deviceId: identifyListedDevice(name),
    labels: const <String>[],
    slotsTotal: slots.total,
    slotsBusy: slots.busy,
    link: RunnerLink.localNetwork,
    online: true,
    acceptingNewRuns: true,
    offers: const <AgentPlace>[defaultAgentPlace],
    allowedHosts: const <String>[],
  );
}

PairingRequest? _buildRequest(String? replacedDeviceName) {
  if (replacedDeviceName == null) {
    return null;
  }
  return PairingRequest(
    deviceName: replacedDeviceName,
    role: DeviceRole.runner,
    keyKind: HardwareKeyKind.secureEnclave,
    codeUsed: galleryPairingSession.code,
    fingerprintWords: const <String>['maple', 'orbit', 'cedar', 'lantern'],
    link: RunnerLink.localNetwork,
    replacedDeviceName: replacedDeviceName,
  );
}

AppDependencies buildDevicesPageDependencies({
  required List<ListedDevice> listedDevices,
  required String thisDeviceName,
  required String? replacedDeviceName,
  required Duration sinceDevicesWereRead,
}) {
  final AppDependencies base = buildGalleryDependencies();
  final List<Workspace> workspaces = base.workspaceRepository.listWorkspaces();
  final ListedDevice thisDevice = listedDevices.firstWhere(
    (ListedDevice listed) => listed.name == thisDeviceName,
  );
  final List<Workspace> openedHere = <Workspace>[
    for (final Workspace workspace in workspaces)
      if (thisDevice.workspaceNames.contains(workspace.name)) workspace,
  ];
  final DateTime lastSeen = base.clock.now().subtract(sinceDevicesWereRead);
  final FakeDeviceRepository devices = FakeDeviceRepository(
    devices: <Device>[
      for (final ListedDevice listed in listedDevices)
        _buildDevice(
          listed,
          workspaces: workspaces,
          openedHere: openedHere,
          lastSeen: lastSeen,
        ),
    ],
    currentDeviceId: identifyListedDevice(thisDeviceName),
    peerAddressProblem: null,
    gitlessFolderPaths: const <String>{},
  );

  return replaceRepositories(
    base,
    workspaceRepository: openedHere.isEmpty
        ? buildNeverLoadedWorkspaces()
        : null,
    deviceRepository: devices,
    runnerRepository: FakeRunnerRepository(
      runners: <Runner>[
        for (final ListedDevice listed in listedDevices)
          if (listed.slots case final BusySlots slots)
            _buildRunner(listed.name, slots),
      ],
      deviceRepository: devices,
      workspaceRepository: base.workspaceRepository,
      thisDeviceOffers: null,
      thisRunnerProblem: null,
    ),
    pairingRepository: FakePairingRepository(
      session: galleryPairingSession,
      request: _buildRequest(replacedDeviceName),
      clock: base.clock,
      deviceRepository: devices,
      joinOutcome: galleryPairingOutcome,
    ),
  );
}
