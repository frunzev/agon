import 'dart:async';

import 'package:agent_orchestration/features/devices/change_role/api.dart';
import 'package:agent_orchestration/features/devices/connect_devices/device_row.dart';
import 'package:agent_orchestration/features/devices/connect_devices/last_clients.dart';
import 'package:agent_orchestration/features/devices/revoke_device/api.dart';
import 'package:agent_orchestration/shared/data/clock.dart';
import 'package:agent_orchestration/shared/data/models/app_server_group.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:agent_orchestration/shared/data/repository/device_repository.dart';
import 'package:agent_orchestration/shared/data/repository/pairing_repository.dart';
import 'package:agent_orchestration/shared/data/repository/runner_repository.dart';
import 'package:agent_orchestration/shared/data/repository/workspace_repository.dart';
import 'package:agent_orchestration/shared/data/rules/device_runners.dart';
import 'package:agent_orchestration/shared/data/rules/runner_reach.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:agent_orchestration/shared/parts/action_refusal.dart';
import 'package:agent_orchestration/shared/presentation/device_data_text.dart';
import 'package:agent_orchestration/shared/presentation/device_names.dart';
import 'package:agent_orchestration/shared/presentation/device_text.dart';
import 'package:agent_orchestration/shared/presentation/name_order.dart';
import 'package:agent_orchestration/shared/presentation/pairing_text.dart';
import 'package:agent_orchestration/shared/presentation/scope_catalog.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:agent_orchestration/shared/widgets/app_dialog.dart';
import 'package:agent_orchestration/shared/widgets/app_icon_button.dart';
import 'package:agent_orchestration/shared/widgets/lists/item_action.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_column.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_row_data.dart';
import 'package:agent_orchestration/shared/widgets/lists/responsive_list.dart';
import 'package:agent_orchestration/shared/widgets/lists/row_actions.dart';
import 'package:agent_orchestration/shared/widgets/page_section.dart';
import 'package:flutter/widgets.dart';

const String allDevicesTitle = 'All your devices';
const List<String> _columnLabels = <String>[
  'Device',
  'Role',
  'Used in',
  'Status',
  '',
];

const String _revokeLabel = 'Revoke';

class AllDevicesSection extends StatelessWidget {
  const AllDevicesSection({
    required this.deviceRepository,
    required this.runnerRepository,
    required this.pairingRepository,
    required this.workspaceRepository,
    required this.catalog,
    required this.clock,
    required this.navigation,
    super.key,
  });

  final DeviceRepository deviceRepository;
  final RunnerRepository runnerRepository;
  final PairingRepository pairingRepository;
  final WorkspaceRepository workspaceRepository;
  final ScopeCatalog catalog;
  final Clock clock;
  final AppNavigation navigation;

  @override
  Widget build(BuildContext context) {
    final AppServerGroup serverGroup = workspaceRepository
        .findAppServerGroup();
    final List<Device> devices = orderDevices(
      deviceRepository.listDevices(),
      deviceRepository.currentDevice().id,
    );

    return PageSection(
      title: allDevicesTitle,
      actions: <Widget>[
        AppButton.primary(
          label: pairDeviceTitle,
          icon: AppIconKind.plus,
          onPressed: () => unawaited(_pairDevice(context)),
        ),
      ],
      children: <Widget>[
        ResponsiveList(
          columns: buildColumnsWithAction(_columnLabels),
          rows: <ListRowData>[
            for (final Device device in devices)
              if (!device.revoked) _buildRow(context, device, serverGroup),
          ],
        ),
      ],
    );
  }

  Future<void> _pairDevice(BuildContext context) async {
    final ActionOutcome outcome = await runShowingRefusal(
      context: context,
      title: allDevicesTitle,
      actionLabel: pairDeviceTitle,
      action: _showPairingCode,
    );

    final bool isDevicesPageShown =
        navigation.currentRoute == const SectionRoute(AppSection.devices);
    if (outcome == ActionOutcome.done && isDevicesPageShown) {
      navigation.openRoute(const PairingCodeRoute());
    }
  }

  Future<void> _showPairingCode() async {
    if (pairingRepository.findActiveSession() == null) {
      await pairingRepository.startPairing();
    }
  }

  ListRowData _buildRow(
    BuildContext context,
    Device device,
    AppServerGroup serverGroup,
  ) {
    final DeviceId thisDeviceId = deviceRepository.currentDevice().id;
    final AppServerMember? serverMember = findAppServerMember(
      group: serverGroup,
      deviceId: device.id,
    );
    final String workspaceNames = describeWorkspaceNames(
      device.workspaces,
      catalog,
    );
    final bool isThisDevice = device.id == thisDeviceId;
    final ItemAction roleChange = ItemAction(
      label: changeDeviceRoleLabel,
      onSelected: () => unawaited(_changeRole(context, device)),
    );
    final bool offersRoleChange = device.kind == DeviceKind.computer;
    final ItemAction revocation = ItemAction(
      label: _revokeLabel,
      onSelected: () =>
          unawaited(_reviewRevoke(context, device, serverMember)),
    );

    return buildDeviceRow(
      device: device,
      thisDeviceId: thisDeviceId,
      serverMember: serverMember,
      onTap: null,
      metaAfterRole: <Widget>[
        Text(workspaceNames),
        Text(_describePresence(device, thisDeviceId)),
      ],
      end: RowActions(
        actions: <Widget>[
          if (offersRoleChange)
            AppIconButton.quiet(
              label: roleChange.label,
              icon: AppIconKind.edit,
              onPressed: roleChange.onSelected,
            ),
          if (!isThisDevice)
            AppButton.secondary(
              label: revocation.label,
              onPressed: revocation.onSelected,
            ),
        ],
      ),
      menuActions: <ItemAction>[
        if (offersRoleChange) roleChange,
        if (!isThisDevice) revocation,
      ],
    );
  }

  String _describePresence(Device device, DeviceId thisDeviceId) {
    final Runner? runner = findDeviceRunner(
      runners: runnerRepository.listRunners(),
      deviceId: device.id,
    );
    final AppServerStatus server = workspaceRepository.findAppServerStatus();
    if (runner != null) {
      final RunnerReach reach = findRunnerReach(
        runner: runner,
        server: server,
      );
      if (reach == RunnerReach.reachable) {
        return onlineDeviceText;
      }
      if (reach == RunnerReach.unreachable) {
        return describeUnreachableDevice(device, clock.now());
      }
    }
    return describeDevicePresence(
      device: device,
      thisDeviceId: thisDeviceId,
      server: server,
      now: clock.now(),
    );
  }

  Future<void> _changeRole(BuildContext context, Device device) async {
    final BuildContext rootContext = Navigator.of(
      context,
      rootNavigator: true,
    ).context;
    final DeviceRole? role = await showAppDialog<DeviceRole>(
      context: context,
      builder: (BuildContext _) => ChangeDeviceRoleDialog(device: device),
    );
    if (role == null || !rootContext.mounted) {
      return;
    }

    await runShowingRefusal(
      context: rootContext,
      title: device.name,
      actionLabel: changeDeviceRoleLabel,
      action: () => deviceRepository.changeDeviceRole(device.id, role),
    );
  }

  Future<void> _reviewRevoke(
    BuildContext context,
    Device device,
    AppServerMember? serverMember,
  ) async {
    final BuildContext rootContext = Navigator.of(
      context,
      rootNavigator: true,
    ).context;
    final List<Device> devices = deviceRepository.listDevices();
    final List<WorkspaceId> lostWorkspaces = listWorkspacesOnlyOpenedBy(
      device: device,
      devices: devices,
    );
    final RevokeChoice? choice = await showAppDialog<RevokeChoice>(
      context: context,
      builder: (BuildContext _) => RevokeDeviceDialog(
        device: device,
        role: describeDeviceRole(
          role: device.role,
          serverMember: serverMember,
        ),
        workspaceNames: describeWorkspaceNames(device.workspaces, catalog),
        lastSeen: describeLastSeen(device.lastSeen, clock.now()),
        pairing: describeDevicePairing(device, DeviceNames(devices)),
        workspaceLoss: describeWorkspaceLoss(lostWorkspaces.length),
      ),
    );
    if (choice != RevokeChoice.revoke || !rootContext.mounted) {
      return;
    }

    await runShowingRefusal(
      context: rootContext,
      title: device.name,
      actionLabel: _revokeLabel,
      action: () => deviceRepository.revokeDevice(device.id),
    );
  }
}
