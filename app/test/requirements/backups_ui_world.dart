import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/clock.dart';
import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/gallery/gallery_identifiers.dart';
import 'package:agent_orchestration/data/gallery/gallery_moments.dart';
import 'package:agent_orchestration/data/gallery/gallery_workspaces.dart';
import 'package:agent_orchestration/data/models/app_server_group.dart';
import 'package:agent_orchestration/data/models/device.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/screens/settings.dart';
import 'package:agent_orchestration/widgets/lists/list_row_main.dart';
import 'package:agent_orchestration/widgets/mixed_text.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../screens/settings/support/settings_screen_harness.dart';
import '../support/app_harness.dart';

const String usualServerHost = 'laptop';

DeviceId identifyBackupMachine(String name) => DeviceId('machine-$name');

Device _buildMachine(String name, DeviceRole role) {
  return Device(
    id: identifyBackupMachine(name),
    name: name,
    role: role,
    kind: DeviceKind.computer,
    keyKind: HardwareKeyKind.secureEnclave,
    signingPublicKey: const <int>[],
    sealingPublicKey: const <int>[],
    workspaces: const <WorkspaceId>[GalleryWorkspaceIds.acme],
    pairedAt: galleryNow,
    approvedBy: null,
    lastSeen: galleryNow,
    revoked: false,
  );
}

final class BackupsUiWorld {
  BackupsUiWorld({required this.tester});

  final WidgetTester tester;
  final Map<String, DeviceRole> _machines = <String, DeviceRole>{};
  final Map<String, int> _changesBehind = <String, int>{};
  late FakeWorkspaceRepository _workspaces;

  void addMachine(String name, DeviceRole role) {
    _machines[name] = role;
  }

  void keepBackup(String name, {required int changesBehind}) {
    addMachine(name, DeviceRole.client);
    _changesBehind[name] = changesBehind;
  }

  void catchUp(String name) {
    _changesBehind[name] = 0;
    _workspaces.groupFoundByRefresh = _buildServerGroup(usualServerHost);
  }

  int countChangesBehind(String name) => _changesBehind[name]!;

  Future<void> openServerSettings({required String thisMachine}) async {
    addMachine(usualServerHost, DeviceRole.client);
    final DeviceId thisDeviceId = identifyBackupMachine(thisMachine);
    _workspaces = FakeWorkspaceRepository(
      workspaces: galleryWorkspaces,
      currentWorkspaceId: GalleryWorkspaceIds.acme,
      appServerStatus: galleryAppServerStatus,
      appServerGroup: _buildServerGroup(thisMachine),
      currentDeviceId: thisDeviceId,
      clock: FixedClock(galleryNow),
    );
    final AppDependencies dependencies = replaceRepositories(
      buildGalleryDependencies(),
      workspaceRepository: _workspaces,
      deviceRepository: FakeDeviceRepository(
        devices: <Device>[
          for (final MapEntry<String, DeviceRole> machine in _machines.entries)
            _buildMachine(machine.key, machine.value),
        ],
        currentDeviceId: thisDeviceId,
        peerAddressProblem: null,
        gitlessFolderPaths: const <String>{},
      ),
    );

    await tester.pumpWidget(const SizedBox.shrink());
    await pumpApp(
      tester,
      size: desktopSize,
      route: settingsRoute,
      dependencies: dependencies,
    );
    await selectSettingsTab(tester, SettingsTab.server);
  }

  AppServerGroup _buildServerGroup(String thisMachine) {
    return AppServerGroup(
      members: <AppServerMember>[
        AppServerMember(
          deviceId: identifyBackupMachine(usualServerHost),
          standing: ServerStanding.active,
          copy: null,
        ),
        for (final MapEntry<String, int> backup in _changesBehind.entries)
          AppServerMember(
            deviceId: identifyBackupMachine(backup.key),
            standing: ServerStanding.backup,
            copy: BackupCopy(
              changesBehind: backup.value,
              verifiedAt: galleryNow,
            ),
          ),
      ],
      thisDeviceStanding: _findStanding(thisMachine),
      canKeepBackup: true,
    );
  }

  ThisDeviceStanding _findStanding(String thisMachine) {
    if (thisMachine == usualServerHost) {
      return ThisDeviceStanding.active;
    }
    if (_changesBehind.containsKey(thisMachine)) {
      return ThisDeviceStanding.backup;
    }
    return ThisDeviceStanding.none;
  }

  bool keepsBackupNow(String name) {
    final DeviceId deviceId = identifyBackupMachine(name);
    return _workspaces.findAppServerGroup().members.any(
      (AppServerMember member) => member.deviceId == deviceId,
    );
  }

  List<String> listMachineTexts(String name) {
    final Finder rows = find.descendant(
      of: find.byType(AppServerSection),
      matching: find.byWidgetPredicate(
        (Widget widget) => widget is ListRowMain && widget.title == name,
      ),
    );
    return <String>[
      for (final ListRowMain row in tester.widgetList<ListRowMain>(rows))
        joinSegmentTexts(row.subtitle),
    ];
  }
}
