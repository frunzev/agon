import 'package:agent_orchestration/features/devices/revoke_device/last_clients.dart';
import 'package:agent_orchestration/features/devices/revoke_device/let_in_devices.dart';
import 'package:agent_orchestration/features/devices/revoke_device/revoke_device_dialog.dart';
import 'package:agent_orchestration/shared/data/clock.dart';
import 'package:agent_orchestration/shared/data/models/app_server_group.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/repository/device_repository.dart';
import 'package:agent_orchestration/shared/data/repository/job_repository.dart';
import 'package:agent_orchestration/shared/data/repository/workspace_repository.dart';
import 'package:agent_orchestration/shared/data/rules/revoked_work.dart';
import 'package:agent_orchestration/shared/parts/action_refusal.dart';
import 'package:agent_orchestration/shared/presentation/device_data_text.dart';
import 'package:agent_orchestration/shared/presentation/device_names.dart';
import 'package:agent_orchestration/shared/presentation/device_text.dart';
import 'package:agent_orchestration/shared/presentation/scope_catalog.dart';
import 'package:agent_orchestration/shared/widgets/app_dialog.dart';
import 'package:flutter/widgets.dart';

const String revokeLabel = 'Revoke';

final class DeviceRevocation {
  const DeviceRevocation({
    required this.deviceRepository,
    required this.jobRepository,
    required this.workspaceRepository,
    required this.catalog,
    required this.clock,
  });

  final DeviceRepository deviceRepository;
  final JobRepository jobRepository;
  final WorkspaceRepository workspaceRepository;
  final ScopeCatalog catalog;
  final Clock clock;

  Future<void> review(BuildContext context, Device device) async {
    final BuildContext rootContext = Navigator.of(
      context,
      rootNavigator: true,
    ).context;
    final List<Device> letIn = listDevicesLetInBy(
      deviceId: device.id,
      thisDeviceId: deviceRepository.currentDevice().id,
      devices: deviceRepository.listDevices(),
    );
    final RevokeChoice? choice = await showAppDialog<RevokeChoice>(
      context: context,
      builder: (BuildContext _) => _buildDialog(device, letIn),
    );
    final List<Device> revoked = switch (choice) {
      RevokeChoice.revoke => <Device>[device],
      RevokeChoice.revokeWithLetIn => <Device>[device, ...letIn],
      RevokeChoice.keep || null => const <Device>[],
    };

    for (final Device next in revoked) {
      if (!rootContext.mounted) {
        return;
      }
      await runShowingRefusal(
        context: rootContext,
        title: next.name,
        actionLabel: revokeLabel,
        action: () => deviceRepository.revokeDevice(next.id),
      );
    }
  }

  RevokeDeviceDialog _buildDialog(Device device, List<Device> letIn) {
    final List<Device> devices = deviceRepository.listDevices();
    final AppServerGroup serverGroup = workspaceRepository
        .findAppServerGroup();
    final AppServerMember? serverMember = findAppServerMember(
      group: serverGroup,
      deviceId: device.id,
    );
    final List<WorkspaceId> lostWorkspaces = listWorkspacesOnlyOpenedBy(
      leaving: <Device>[device],
      devices: devices,
    );
    final List<WorkspaceId> lostWithLetIn = listWorkspacesOnlyOpenedBy(
      leaving: <Device>[device, ...letIn],
      devices: devices,
    );
    final List<Task> stoppedJobs = listJobsSavedBy(<DeviceId>{
      device.id,
    }, jobRepository.listJobs());
    final List<Task> letInJobs = listJobsSavedBy(<DeviceId>{
      for (final Device other in letIn) other.id,
    }, jobRepository.listJobs());

    return RevokeDeviceDialog(
      device: device,
      role: describeDeviceRole(role: device.role, serverMember: serverMember),
      workspaceNames: describeWorkspaceNames(device.workspaces, catalog),
      lastSeen: describeLastSeen(device.lastSeen, clock.now()),
      pairing: describeDevicePairing(device, DeviceNames(devices)),
      workspaceLoss: describeWorkspaceLoss(lostWorkspaces.length),
      letInLoss: lostWithLetIn.length == lostWorkspaces.length
          ? null
          : describeLetInLoss(lostWithLetIn.length),
      serverChange: describeServerChange(
        serverMember: serverMember,
        ownMember: findAppServerMember(
          group: serverGroup,
          deviceId: deviceRepository.currentDevice().id,
        ),
      ),
      stoppedJobs: <String>[for (final Task job in stoppedJobs) job.title],
      letIn: <String>[for (final Device other in letIn) other.name],
      letInJobs: <String>[for (final Task job in letInJobs) job.title],
    );
  }
}
