import 'package:agent_orchestration/shared/data/models/app_server_group.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:agent_orchestration/shared/data/repository/workspace_repository.dart';
import 'package:flutter/foundation.dart';

final class StoppingAppServerRepository extends ChangeNotifier
    implements WorkspaceRepository {
  StoppingAppServerRepository(this._stored) {
    _stored.addListener(notifyListeners);
  }

  final WorkspaceRepository _stored;
  AppServerStatus? _stoppedStatus;

  void stopAppServer() {
    final AppServerStatus status = _stored.findAppServerStatus();
    _stoppedStatus = AppServerStatus(
      address: status.address,
      state: AppServerState.unreachable,
      lastConnectedAt: status.lastConnectedAt,
      retryInterval: status.retryInterval,
    );
    notifyListeners();
  }

  @override
  void dispose() {
    _stored.removeListener(notifyListeners);
    super.dispose();
  }

  @override
  AppServerStatus findAppServerStatus() {
    return _stoppedStatus ?? _stored.findAppServerStatus();
  }

  @override
  Future<AppServerStatus> retryAppServer() async => findAppServerStatus();

  @override
  List<Workspace> listWorkspaces() => _stored.listWorkspaces();

  @override
  Workspace currentWorkspace() => _stored.currentWorkspace();

  @override
  Future<Workspace> switchWorkspace(WorkspaceId workspaceId) {
    return _stored.switchWorkspace(workspaceId);
  }

  @override
  Future<Workspace> createWorkspace({required String name}) {
    return _stored.createWorkspace(name: name);
  }

  @override
  Future<Workspace> renameWorkspace({
    required WorkspaceId workspaceId,
    required String name,
  }) {
    return _stored.renameWorkspace(workspaceId: workspaceId, name: name);
  }

  @override
  Future<void> deleteWorkspace(WorkspaceId workspaceId) {
    return _stored.deleteWorkspace(workspaceId);
  }

  @override
  Future<Workspace> saveProtectedFiles({
    required WorkspaceId workspaceId,
    required List<String> patterns,
  }) {
    return _stored.saveProtectedFiles(
      workspaceId: workspaceId,
      patterns: patterns,
    );
  }

  @override
  Future<Workspace> resetProtectedFiles(WorkspaceId workspaceId) {
    return _stored.resetProtectedFiles(workspaceId);
  }

  @override
  Future<Workspace> changeApprovalPolicy({
    required WorkspaceId workspaceId,
    required ApprovalPolicy approvalPolicy,
  }) {
    return _stored.changeApprovalPolicy(
      workspaceId: workspaceId,
      approvalPolicy: approvalPolicy,
    );
  }

  @override
  AppServerGroup findAppServerGroup() => _stored.findAppServerGroup();

  @override
  void refreshAppServerGroup() => _stored.refreshAppServerGroup();

  @override
  Future<AppServerGroup> startServerBackup() => _stored.startServerBackup();

  @override
  Future<AppServerGroup> stopServerBackup() => _stored.stopServerBackup();

  @override
  Future<AppServerGroup> requestServerBackup(DeviceId deviceId) {
    return _stored.requestServerBackup(deviceId);
  }

  @override
  Future<AppServerGroup> withdrawServerBackup(DeviceId deviceId) {
    return _stored.withdrawServerBackup(deviceId);
  }
}
