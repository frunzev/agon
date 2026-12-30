import 'package:agent_orchestration/features/devices/keep_backup/machine_backup_switch.dart';
import 'package:agent_orchestration/features/devices/keep_backup/server_group_text.dart';
import 'package:agent_orchestration/shared/data/clock.dart';
import 'package:agent_orchestration/shared/data/models/app_server_group.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:agent_orchestration/shared/data/repository/device_repository.dart';
import 'package:agent_orchestration/shared/data/repository/workspace_repository.dart';
import 'package:agent_orchestration/shared/data/rules/device_roles.dart';
import 'package:agent_orchestration/shared/data/rules/setup_input_rules.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/presentation/device_data_text.dart';
import 'package:agent_orchestration/shared/presentation/device_names.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_row_data.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_row_main.dart';
import 'package:agent_orchestration/shared/widgets/lists/responsive_list.dart';
import 'package:agent_orchestration/shared/widgets/mixed_text.dart';
import 'package:agent_orchestration/shared/widgets/page_section.dart';
import 'package:agent_orchestration/shared/widgets/periodic_refresh.dart';
import 'package:agent_orchestration/shared/widgets/status_label.dart';
import 'package:flutter/widgets.dart';

const String _sectionTitle = 'App server';

StatusLabel buildAppServerStatusLabel(AppServerState state) {
  switch (state) {
    case AppServerState.online:
      return const StatusLabel(
        text: 'Online',
        tone: StatusTone.normal,
        icon: AppIconKind.online,
      );
    case AppServerState.unreachable:
      return const StatusLabel(
        text: 'Unreachable',
        tone: StatusTone.attention,
        icon: AppIconKind.offline,
      );
  }
}

class AppServerSection extends StatelessWidget {
  const AppServerSection({
    required this.workspaceRepository,
    required this.deviceRepository,
    required this.clock,
    super.key,
  });

  final WorkspaceRepository workspaceRepository;
  final DeviceRepository deviceRepository;
  final Clock clock;

  @override
  Widget build(BuildContext context) {
    final AppServerStatus server = workspaceRepository.findAppServerStatus();
    final AppServerGroup group = workspaceRepository.findAppServerGroup();

    return PeriodicRefresh(
      onRefresh: workspaceRepository.refreshAppServerGroup,
      child: PageSection(
        title: _sectionTitle,
        children: <Widget>[
          ResponsiveList.plain(rows: _buildRows(server, group)),
        ],
      ),
    );
  }

  List<ListRowData> _buildRows(AppServerStatus server, AppServerGroup group) {
    if (group.members.isEmpty) {
      return <ListRowData>[
        _buildServerRow(
          title: describeServerHost(server.address),
          description: activeServerText,
          end: buildAppServerStatusLabel(server.state),
        ),
      ];
    }

    final List<Device> devices = deviceRepository.listDevices();
    final DeviceNames deviceNames = DeviceNames(devices);

    return <ListRowData>[
      for (final AppServerMember member in orderAppServerMembers(
        group.members,
      ))
        _buildMemberRow(
          member: member,
          deviceName: deviceNames.describeDevice(member.deviceId),
          serverState: server.state,
        ),
      for (final Device device in devices)
        if (_canTurnBackupOn(device, group))
          _buildMachineWithoutBackupRow(device, group),
    ];
  }

  ListRowData _buildMemberRow({
    required AppServerMember member,
    required String deviceName,
    required AppServerState serverState,
  }) {
    final String devicePrefix = _describeDevicePrefix(member.deviceId);
    if (member.standing == ServerStanding.active) {
      return _buildServerRow(
        title: deviceName,
        description: '$devicePrefix$activeServerText',
        end: buildAppServerStatusLabel(serverState),
      );
    }

    final String copyState = describeBackupLag(
      copy: member.copy,
      serverState: serverState,
      now: clock.now(),
    );
    return _buildServerRow(
      title: deviceName,
      description: '$devicePrefix${describeServerBackup(copyState)}',
      end: _buildMachineSwitch(
        deviceId: member.deviceId,
        deviceName: deviceName,
        isOn: true,
      ),
    );
  }

  bool _canTurnBackupOn(Device device, AppServerGroup group) {
    final AppServerMember? member = findAppServerMember(
      group: group,
      deviceId: device.id,
    );
    if (member != null) {
      return false;
    }
    if (_isThisDevice(device.id)) {
      return group.canKeepBackup;
    }
    return canDeviceKeepServerBackup(device);
  }

  ListRowData _buildMachineWithoutBackupRow(
    Device device,
    AppServerGroup group,
  ) {
    final bool isBackupRequested = group.requestedBackups.contains(device.id);
    final String backupState = describeMachineWithoutBackup(
      isBackupRequested: isBackupRequested,
    );
    return _buildServerRow(
      title: device.name,
      description: '${_describeDevicePrefix(device.id)}$backupState',
      end: _buildMachineSwitch(
        deviceId: device.id,
        deviceName: device.name,
        isOn: isBackupRequested,
      ),
    );
  }

  Widget _buildMachineSwitch({
    required DeviceId deviceId,
    required String deviceName,
    required bool isOn,
  }) {
    if (_isThisDevice(deviceId)) {
      return MachineBackupSwitch(
        deviceName: deviceName,
        isOn: isOn,
        onTurnedOn: workspaceRepository.startServerBackup,
        onTurnedOff: workspaceRepository.stopServerBackup,
      );
    }
    return MachineBackupSwitch(
      deviceName: deviceName,
      isOn: isOn,
      onTurnedOn: () => workspaceRepository.requestServerBackup(deviceId),
      onTurnedOff: () => workspaceRepository.withdrawServerBackup(deviceId),
    );
  }

  ListRowData _buildServerRow({
    required String title,
    required String description,
    required Widget end,
  }) {
    return ListRowData(
      main: ListRowMain.monospace(
        title: title,
        subtitle: <TextSegment>[TextSegment(description)],
      ),
      end: end,
    );
  }

  String _describeDevicePrefix(DeviceId deviceId) {
    return _isThisDevice(deviceId) ? thisDevicePrefix : '';
  }

  bool _isThisDevice(DeviceId deviceId) {
    return deviceId == deviceRepository.currentDevice().id;
  }
}
