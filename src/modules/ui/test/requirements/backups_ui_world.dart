import 'package:agent_orchestration/features/devices/keep_backup/app_server_section.dart';
import 'package:agent_orchestration/features/main_window/startup/old_copy.dart';
import 'package:agent_orchestration/features/workspaces/create_workspace/workspace_settings_screen.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/app_server_group.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_row_main.dart';
import 'package:agent_orchestration/shared/widgets/mixed_text.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../features/main_window/settings/support/settings_screen_harness.dart';
import '../features/main_window/startup/support/pending_app_starts.dart';
import '../support/app_harness.dart';
import '../support/fakes.dart';
import '../support/fixed_clock.dart';
import '../support/gallery/gallery_identifiers.dart';
import '../support/gallery/gallery_moments.dart';
import '../support/gallery/gallery_workspaces.dart';
import 'paired_computers.dart';

const String usualServerHost = 'laptop';

DeviceId identifyBackupMachine(String name) => DeviceId('machine-$name');

final class BackupsUiWorld {
  BackupsUiWorld({required this.tester});

  final WidgetTester tester;
  final PendingAppStarts appStarts = PendingAppStarts();
  OldCopy? oldCopy;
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
            buildPairedComputer(
              id: identifyBackupMachine(machine.key),
              name: machine.key,
              role: machine.value,
              approvedBy: null,
              workspaceId: GalleryWorkspaceIds.acme,
            ),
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
      canKeepBackup: true,
    );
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
