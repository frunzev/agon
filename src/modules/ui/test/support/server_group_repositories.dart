import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/app_server_group.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:agent_orchestration/shared/data/repository/workspace_repository.dart';
import 'package:flutter/widgets.dart';

import 'app_harness.dart';
import 'fakes.dart';
import 'fixed_clock.dart';
import 'gallery/gallery_identifiers.dart';
import 'gallery/gallery_moments.dart';
import 'gallery/gallery_workspaces.dart';

typedef ServerBackupChange = Future<AppServerGroup> Function();

FakeWorkspaceRepository buildServerGroupRepository(AppServerGroup group) {
  return FakeWorkspaceRepository(
    workspaces: galleryWorkspaces,
    currentWorkspaceId: GalleryWorkspaceIds.acme,
    appServerStatus: galleryAppServerStatus,
    appServerGroup: group,
    currentDeviceId: GalleryDeviceIds.airLaptop,
    clock: FixedClock(galleryNow),
  );
}

AppDependencies buildDependenciesWithServerDown({
  Set<DeviceId> answeringDevices = const <DeviceId>{
    GalleryDeviceIds.macStudio,
    GalleryDeviceIds.officeServer,
  },
  DeviceId? serverDeviceId,
}) {
  final AppDependencies base = buildGalleryDependencies();

  return replaceRepositories(
    base,
    workspaceRepository: FakeWorkspaceRepository(
      workspaces: galleryWorkspaces,
      currentWorkspaceId: GalleryWorkspaceIds.acme,
      appServerStatus: AppServerStatus(
        address: 'relay.acme.dev',
        state: AppServerState.unreachable,
        lastConnectedAt: galleryToday(14, 12),
        retryInterval: const Duration(seconds: 10),
        answeringDevices: answeringDevices,
        deviceId: serverDeviceId,
      ),
      appServerGroup: galleryAppServerGroup,
      currentDeviceId: GalleryDeviceIds.airLaptop,
      clock: FixedClock(galleryNow),
    ),
  );
}

final class ScriptedServerBackupRepository implements WorkspaceRepository {
  ScriptedServerBackupRepository({
    required FakeWorkspaceRepository inner,
    required ServerBackupChange startBackup,
  }) : _inner = inner,
       _startBackup = startBackup;

  final FakeWorkspaceRepository _inner;
  final ServerBackupChange _startBackup;
  int startCount = 0;

  @override
  void addListener(VoidCallback listener) => _inner.addListener(listener);

  @override
  void removeListener(VoidCallback listener) {
    _inner.removeListener(listener);
  }

  @override
  List<Workspace> listWorkspaces() => _inner.listWorkspaces();

  @override
  Workspace currentWorkspace() => _inner.currentWorkspace();

  @override
  Future<Workspace> switchWorkspace(WorkspaceId workspaceId) {
    return _inner.switchWorkspace(workspaceId);
  }

  @override
  Future<Workspace> createWorkspace({required String name}) {
    return _inner.createWorkspace(name: name);
  }

  @override
  Future<Workspace> renameWorkspace({
    required WorkspaceId workspaceId,
    required String name,
  }) {
    return _inner.renameWorkspace(workspaceId: workspaceId, name: name);
  }

  @override
  Future<void> deleteWorkspace(WorkspaceId workspaceId) {
    return _inner.deleteWorkspace(workspaceId);
  }

  @override
  Future<Workspace> saveProtectedFiles({
    required WorkspaceId workspaceId,
    required List<String> patterns,
  }) {
    return _inner.saveProtectedFiles(
      workspaceId: workspaceId,
      patterns: patterns,
    );
  }

  @override
  Future<Workspace> resetProtectedFiles(WorkspaceId workspaceId) {
    return _inner.resetProtectedFiles(workspaceId);
  }

  @override
  Future<Workspace> changeApprovalPolicy({
    required WorkspaceId workspaceId,
    required ApprovalPolicy approvalPolicy,
  }) {
    return _inner.changeApprovalPolicy(
      workspaceId: workspaceId,
      approvalPolicy: approvalPolicy,
    );
  }

  @override
  AppServerStatus findAppServerStatus() => _inner.findAppServerStatus();

  @override
  Future<AppServerStatus> retryAppServer() => _inner.retryAppServer();

  @override
  AppServerGroup findAppServerGroup() => _inner.findAppServerGroup();

  @override
  void refreshAppServerGroup() => _inner.refreshAppServerGroup();

  @override
  Future<AppServerGroup> startServerBackup() {
    startCount += 1;
    return _startBackup();
  }

  @override
  Future<AppServerGroup> stopServerBackup() => _inner.stopServerBackup();

  @override
  Future<AppServerGroup> requestServerBackup(DeviceId deviceId) {
    return _inner.requestServerBackup(deviceId);
  }

  @override
  Future<AppServerGroup> withdrawServerBackup(DeviceId deviceId) {
    return _inner.withdrawServerBackup(deviceId);
  }
}
