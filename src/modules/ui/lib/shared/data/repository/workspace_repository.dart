import 'package:agent_orchestration/shared/data/models/app_server_group.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:flutter/foundation.dart';

abstract interface class WorkspaceRepository implements Listenable {
  List<Workspace> listWorkspaces();

  Workspace currentWorkspace();

  Future<Workspace> switchWorkspace(WorkspaceId workspaceId);

  Future<Workspace> createWorkspace({required String name});

  Future<Workspace> renameWorkspace({
    required WorkspaceId workspaceId,
    required String name,
  });

  Future<void> deleteWorkspace(WorkspaceId workspaceId);

  Future<Workspace> saveProtectedFiles({
    required WorkspaceId workspaceId,
    required List<String> patterns,
  });

  Future<Workspace> resetProtectedFiles(WorkspaceId workspaceId);

  Future<Workspace> changeApprovalPolicy({
    required WorkspaceId workspaceId,
    required ApprovalPolicy approvalPolicy,
  });

  AppServerStatus findAppServerStatus();

  Future<AppServerStatus> retryAppServer();

  AppServerGroup findAppServerGroup();

  void refreshAppServerGroup();

  Future<AppServerGroup> startServerBackup();

  Future<AppServerGroup> stopServerBackup();

  Future<AppServerGroup> requestServerBackup(DeviceId deviceId);

  Future<AppServerGroup> withdrawServerBackup(DeviceId deviceId);
}
