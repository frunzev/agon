import 'package:agent_orchestration/shared/data/models/app_server_group.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/pairing.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:agent_orchestration/shared/data/repository/device_repository.dart';
import 'package:agent_orchestration/shared/data/repository/pairing_repository.dart';
import 'package:agent_orchestration/shared/data/repository/workspace_repository.dart';
import 'package:flutter/foundation.dart';

import 'forwarding_project_repository.dart';
import 'planned_refusal.dart';

final class RefusingPairingRepository implements PairingRepository {
  RefusingPairingRepository({required this.stored, required this.refusal});

  final PairingRepository stored;
  final PlannedRefusal refusal;

  @override
  void addListener(VoidCallback listener) => stored.addListener(listener);

  @override
  void removeListener(VoidCallback listener) {
    stored.removeListener(listener);
  }

  @override
  PairingSession? findActiveSession() => stored.findActiveSession();

  @override
  Future<PairingSession> startPairing() {
    return refusal.refuseOr(stored.startPairing);
  }

  @override
  PairingRequest? findPendingRequest() => stored.findPendingRequest();

  @override
  Future<Device> approvePairing(List<WorkspaceId> workspaces) {
    return refusal.refuseOr(() => stored.approvePairing(workspaces));
  }

  @override
  Future<void> rejectPairing() => refusal.refuseOr(stored.rejectPairing);

  @override
  Future<void> cancelPairing() => refusal.refuseOr(stored.cancelPairing);

  @override
  WaitingJoin? findWaitingJoin() => stored.findWaitingJoin();

  @override
  void answerJoinWords(JoinWordsAnswer answer) {
    stored.answerJoinWords(answer);
  }

  @override
  Future<PairingOutcome?> continueSavedJoin() => stored.continueSavedJoin();

  @override
  Future<PairingOutcome> joinWithCode({
    required String? serverAddress,
    required String code,
    required String deviceName,
    required DeviceRole role,
  }) {
    return stored.joinWithCode(
      serverAddress: serverAddress,
      code: code,
      deviceName: deviceName,
      role: role,
    );
  }

  @override
  Future<PairingOutcome> createHostedAccount({
    required String workspaceName,
    required String deviceName,
    required DeviceRole role,
  }) {
    return stored.createHostedAccount(
      workspaceName: workspaceName,
      deviceName: deviceName,
      role: role,
    );
  }
}

final class RefusingWorkspaceRepository implements WorkspaceRepository {
  RefusingWorkspaceRepository({required this.stored, required this.refusal});

  final WorkspaceRepository stored;
  final PlannedRefusal refusal;

  @override
  void addListener(VoidCallback listener) => stored.addListener(listener);

  @override
  void removeListener(VoidCallback listener) {
    stored.removeListener(listener);
  }

  @override
  List<Workspace> listWorkspaces() => stored.listWorkspaces();

  @override
  Workspace currentWorkspace() => stored.currentWorkspace();

  @override
  Future<Workspace> switchWorkspace(WorkspaceId workspaceId) {
    return refusal.refuseOr(() => stored.switchWorkspace(workspaceId));
  }

  @override
  Future<Workspace> createWorkspace({required String name}) {
    return refusal.refuseOr(() => stored.createWorkspace(name: name));
  }

  @override
  Future<Workspace> renameWorkspace({
    required WorkspaceId workspaceId,
    required String name,
  }) {
    return stored.renameWorkspace(workspaceId: workspaceId, name: name);
  }

  @override
  Future<void> deleteWorkspace(WorkspaceId workspaceId) {
    return stored.deleteWorkspace(workspaceId);
  }

  @override
  Future<Workspace> saveProtectedFiles({
    required WorkspaceId workspaceId,
    required List<String> patterns,
  }) {
    return stored.saveProtectedFiles(
      workspaceId: workspaceId,
      patterns: patterns,
    );
  }

  @override
  Future<Workspace> resetProtectedFiles(WorkspaceId workspaceId) {
    return stored.resetProtectedFiles(workspaceId);
  }

  @override
  Future<Workspace> changeApprovalPolicy({
    required WorkspaceId workspaceId,
    required ApprovalPolicy approvalPolicy,
  }) {
    return refusal.refuseOr(
      () => stored.changeApprovalPolicy(
        workspaceId: workspaceId,
        approvalPolicy: approvalPolicy,
      ),
    );
  }

  @override
  AppServerStatus findAppServerStatus() => stored.findAppServerStatus();

  @override
  Future<AppServerStatus> retryAppServer() {
    return refusal.refuseOr(stored.retryAppServer);
  }

  @override
  AppServerGroup findAppServerGroup() => stored.findAppServerGroup();

  @override
  void refreshAppServerGroup() => stored.refreshAppServerGroup();

  @override
  Future<AppServerGroup> startServerBackup() => stored.startServerBackup();

  @override
  Future<AppServerGroup> stopServerBackup() => stored.stopServerBackup();

  @override
  Future<AppServerGroup> requestServerBackup(DeviceId deviceId) {
    return stored.requestServerBackup(deviceId);
  }

  @override
  Future<AppServerGroup> withdrawServerBackup(DeviceId deviceId) {
    return stored.withdrawServerBackup(deviceId);
  }
}

final class RefusingDeviceRepository implements DeviceRepository {
  RefusingDeviceRepository({required this.stored, required this.refusal});

  final DeviceRepository stored;
  final PlannedRefusal refusal;

  @override
  void addListener(VoidCallback listener) => stored.addListener(listener);

  @override
  void removeListener(VoidCallback listener) {
    stored.removeListener(listener);
  }

  @override
  List<Device> listDevices() => stored.listDevices();

  @override
  Future<void> refreshDevices() => stored.refreshDevices();

  @override
  Device findDevice(DeviceId deviceId) => stored.findDevice(deviceId);

  @override
  Device currentDevice() => stored.currentDevice();

  @override
  String? findPeerAddressProblem() => stored.findPeerAddressProblem();

  @override
  Set<DeviceId> listOfflineDeviceIds() => stored.listOfflineDeviceIds();

  @override
  Future<Device> changeDeviceRole(DeviceId deviceId, DeviceRole role) {
    return refusal.refuseOr(() => stored.changeDeviceRole(deviceId, role));
  }

  @override
  Future<CheckedFolder> checkLocalFolder(String path) {
    return stored.checkLocalFolder(path);
  }

  @override
  Future<CheckedFolder> createLocalFolder({
    required String parent,
    required String name,
  }) {
    return stored.createLocalFolder(parent: parent, name: name);
  }

  @override
  Future<Device> revokeDevice(DeviceId deviceId) {
    return refusal.refuseOr(() => stored.revokeDevice(deviceId));
  }

  @override
  Future<Device> addDeviceToWorkspace(
    DeviceId deviceId,
    WorkspaceId workspaceId,
  ) {
    return refusal.refuseOr(
      () => stored.addDeviceToWorkspace(deviceId, workspaceId),
    );
  }

  @override
  Future<Device> removeDeviceFromWorkspace(
    DeviceId deviceId,
    WorkspaceId workspaceId,
  ) {
    return refusal.refuseOr(
      () => stored.removeDeviceFromWorkspace(deviceId, workspaceId),
    );
  }
}

final class RefusingProjectRepository extends ForwardingProjectRepository {
  RefusingProjectRepository({required super.stored, required this.refusal});

  final PlannedRefusal refusal;

  @override
  Future<Project> createProject(ProjectDraft draft) {
    return refusal.refuseOr(() => stored.createProject(draft));
  }

  @override
  Future<Project> removeRepository(ProjectId projectId, String address) {
    return refusal.refuseOr(() => stored.removeRepository(projectId, address));
  }
}
