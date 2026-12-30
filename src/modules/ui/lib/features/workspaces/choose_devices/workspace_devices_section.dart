import 'dart:async';

import 'package:agent_orchestration/features/agents/api.dart';
import 'package:agent_orchestration/features/devices/api.dart';
import 'package:agent_orchestration/features/tasks/api.dart';
import 'package:agent_orchestration/features/workspaces/choose_devices/add_workspace_device_dialog.dart';
import 'package:agent_orchestration/features/workspaces/choose_devices/item_actions.dart';
import 'package:agent_orchestration/features/workspaces/choose_devices/slots_indicator.dart';
import 'package:agent_orchestration/shared/data/clock.dart';
import 'package:agent_orchestration/shared/data/models/app_server_group.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:agent_orchestration/shared/data/repository/device_repository.dart';
import 'package:agent_orchestration/shared/data/repository/runner_repository.dart';
import 'package:agent_orchestration/shared/data/repository/workspace_repository.dart';
import 'package:agent_orchestration/shared/data/rules/device_runners.dart';
import 'package:agent_orchestration/shared/data/rules/runner_reach.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/parts/action_refusal.dart';
import 'package:agent_orchestration/shared/presentation/device_data_text.dart';
import 'package:agent_orchestration/shared/presentation/device_text.dart';
import 'package:agent_orchestration/shared/presentation/name_order.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:agent_orchestration/shared/widgets/app_icon_button.dart';
import 'package:agent_orchestration/shared/widgets/lists/item_action.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_column.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_row_data.dart';
import 'package:agent_orchestration/shared/widgets/lists/responsive_list.dart';
import 'package:agent_orchestration/shared/widgets/lists/row_actions.dart';
import 'package:agent_orchestration/shared/widgets/page_section.dart';
import 'package:flutter/material.dart';

const String _noSlotsText = '—';
const List<String> _memberColumnLabels = <String>[
  'Device',
  'Role',
  'Slots',
  'Status',
  '',
];

List<Device> listWorkspaceMembers({
  required List<Device> devices,
  required WorkspaceId workspaceId,
}) {
  return <Device>[
    for (final Device device in devices)
      if (!device.revoked && device.workspaces.contains(workspaceId)) device,
  ];
}

const String _addDeviceLabel = 'Add a device';
const String _removeDeviceLabel = 'Remove';

class WorkspaceDevicesSection extends StatelessWidget {
  const WorkspaceDevicesSection({
    required this.workspaceRepository,
    required this.deviceRepository,
    required this.runnerRepository,
    required this.clock,
    required this.navigation,
    super.key,
  });

  final WorkspaceRepository workspaceRepository;
  final DeviceRepository deviceRepository;
  final RunnerRepository runnerRepository;
  final Clock clock;
  final AppNavigation navigation;

  @override
  Widget build(BuildContext context) {
    final Workspace workspace = workspaceRepository.currentWorkspace();
    final List<Device> members = orderDevices(
      listWorkspaceMembers(
        devices: deviceRepository.listDevices(),
        workspaceId: workspace.id,
      ),
      deviceRepository.currentDevice().id,
    );

    return PageSection(
      title: 'In ${workspace.name}',
      actions: <Widget>[
        AppButton.secondary(
          label: _addDeviceLabel,
          icon: AppIconKind.plus,
          onPressed: () => unawaited(_addDevice(context, workspace)),
        ),
      ],
      children: <Widget>[
        ResponsiveList(
          columns: buildColumnsWithAction(_memberColumnLabels),
          rows: <ListRowData>[
            for (final Device device in members)
              _buildMemberRow(context, device, workspace.id),
          ],
        ),
      ],
    );
  }

  ListRowData _buildMemberRow(
    BuildContext context,
    Device device,
    WorkspaceId workspaceId,
  ) {
    final DeviceId thisDeviceId = deviceRepository.currentDevice().id;
    final AppServerMember? serverMember = findAppServerMember(
      group: workspaceRepository.findAppServerGroup(),
      deviceId: device.id,
    );
    final Runner? runner = findDeviceRunner(
      runners: runnerRepository.listRunners(),
      deviceId: device.id,
    );
    final bool isThisDevice = device.id == thisDeviceId;
    final RunnerDetailRoute runnerPage = RunnerDetailRoute(device.id);
    final ItemAction? terminalOpening = _offerTerminal(runner);
    final ItemAction removal = ItemAction(
      label: _removeDeviceLabel,
      onSelected: () => unawaited(
        _removeDevice(context, device: device, workspaceId: workspaceId),
      ),
    );

    return buildDeviceRow(
      device: device,
      thisDeviceId: thisDeviceId,
      serverMember: serverMember,
      metaAfterRole: _buildRunnerMeta(device, thisDeviceId, runner),
      end: _buildRowActions(
        terminalOpening: terminalOpening,
        removal: isThisDevice ? null : removal,
      ),
      onTap: runner == null ? null : () => navigation.openRoute(runnerPage),
      menuActions: <ItemAction>[
        if (runner != null)
          buildRouteAction(
            label: openItemLabel,
            navigation: navigation,
            route: runnerPage,
          ),
        ?terminalOpening,
        if (!isThisDevice) removal,
      ],
    );
  }

  ItemAction? _offerTerminal(Runner? runner) {
    if (runner == null) {
      return null;
    }
    final bool isOffered = offersNewTerminal(
      runner: runner,
      server: workspaceRepository.findAppServerStatus(),
      thisDevice: deviceRepository.currentDevice(),
    );
    if (!isOffered) {
      return null;
    }
    return buildRouteAction(
      label: openTerminalLabel,
      navigation: navigation,
      route: RunnerTerminalRoute(runner.deviceId),
    );
  }

  Widget? _buildRowActions({
    required ItemAction? terminalOpening,
    required ItemAction? removal,
  }) {
    if (terminalOpening == null && removal == null) {
      return null;
    }
    return RowActions(
      actions: <Widget>[
        if (terminalOpening != null)
          AppIconButton.quiet(
            label: terminalOpening.label,
            icon: AppIconKind.terminal,
            onPressed: terminalOpening.onSelected,
          ),
        if (removal != null)
          AppButton.quiet(label: removal.label, onPressed: removal.onSelected),
      ],
    );
  }

  List<Widget> _buildRunnerMeta(
    Device device,
    DeviceId thisDeviceId,
    Runner? runner,
  ) {
    final AppServerStatus server = workspaceRepository.findAppServerStatus();
    if (runner == null) {
      final String presence = describeDevicePresence(
        device: device,
        thisDeviceId: thisDeviceId,
        server: server,
        now: clock.now(),
      );
      return <Widget>[const Text(_noSlotsText), Text(presence)];
    }

    final RunnerReach reach = findRunnerReach(runner: runner, server: server);
    return <Widget>[
      _buildSlots(runner, reach),
      buildRunnerStatusLabel(runner: runner, reach: reach),
    ];
  }

  Widget _buildSlots(Runner runner, RunnerReach reach) {
    switch (reach) {
      case RunnerReach.offline:
        return const Text('None free');
      case RunnerReach.unreachable:
        return const Text('Unknown');
      case RunnerReach.reachable:
        return SlotsIndicator(
          total: runner.slotsTotal,
          busy: runner.slotsBusy,
        );
    }
  }

  Future<void> _removeDevice(
    BuildContext context, {
    required Device device,
    required WorkspaceId workspaceId,
  }) {
    return runShowingRefusal(
      context: context,
      title: device.name,
      actionLabel: _removeDeviceLabel,
      action: () =>
          deviceRepository.removeDeviceFromWorkspace(device.id, workspaceId),
    );
  }

  Future<void> _addDevice(BuildContext context, Workspace workspace) async {
    final BuildContext rootContext = Navigator.of(
      context,
      rootNavigator: true,
    ).context;
    final List<Device> outsiders = <Device>[
      for (final Device device in deviceRepository.listDevices())
        if (!device.revoked && !device.workspaces.contains(workspace.id))
          device,
    ];

    final DeviceId? chosenDeviceId = await showAddWorkspaceDeviceDialog(
      context: context,
      workspaceName: workspace.name,
      candidates: outsiders,
    );
    if (chosenDeviceId == null || !rootContext.mounted) {
      return;
    }

    await runShowingRefusal(
      context: rootContext,
      title: _addDeviceLabel,
      actionLabel: _addDeviceLabel,
      action: () =>
          deviceRepository.addDeviceToWorkspace(chosenDeviceId, workspace.id),
    );
  }
}
