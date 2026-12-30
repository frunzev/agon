import 'package:agent_orchestration/shared/data/clock.dart';
import 'package:agent_orchestration/shared/data/models/app_server_group.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:agent_orchestration/shared/data/node_backed/identifier_order.dart';
import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/shared/data/repository/workspace_lookups.dart';
import 'package:agent_orchestration/shared/data/repository/workspace_repository.dart';
import 'package:agent_orchestration/shared/data/rules/record_lists.dart';
import 'package:agent_orchestration/shared/data/rules/trimmed_names.dart';
import 'package:flutter/foundation.dart';

import '../fakes.dart';
import '../record_changes.dart';
import '../rules/default_protected_patterns.dart';
import '../rules/identifier_listing.dart';
import '../rules/protected_patterns.dart';
import 'fake_server_backups.dart';
import 'fake_workspace_contents.dart';

const String _workspaceKind = 'workspace';
const String _createdWorkspacePrefix = 'created-workspace-';
const String _lastWorkspaceProblem = 'The last workspace cannot be deleted.';

String _identifyWorkspace(Workspace workspace) => workspace.id.value;

final class FakeWorkspaceRepository extends ChangeNotifier
    with WorkspaceLookups
    implements WorkspaceRepository {
  FakeWorkspaceRepository({
    required List<Workspace> workspaces,
    required WorkspaceId currentWorkspaceId,
    required AppServerStatus appServerStatus,
    required AppServerGroup appServerGroup,
    required DeviceId currentDeviceId,
    required Clock clock,
  }) : _workspaces = listInIdentifierOrder(
         workspaces,
         identify: _identifyWorkspace,
       ),
       _currentWorkspaceId = currentWorkspaceId,
       _appServerStatus = appServerStatus,
       _appServerGroup = appServerGroup,
       _currentDeviceId = currentDeviceId,
       _clock = clock {
    refuseDuplicateIdentifiers(
      workspaces,
      identify: _identifyWorkspace,
      kind: _workspaceKind,
    );
    findWorkspace(currentWorkspaceId);
  }

  final Clock _clock;
  final DeviceId _currentDeviceId;
  List<Workspace> _workspaces;
  WorkspaceId _currentWorkspaceId;
  AppServerStatus _appServerStatus;
  AppServerGroup _appServerGroup;
  int _createdWorkspaceCount = 0;
  FakeWorkspaceContents? linkedContents;
  AppServerGroup? groupFoundByRefresh;

  @override
  List<Workspace> get storedWorkspaces => _workspaces;

  @override
  Workspace currentWorkspace() => findWorkspace(_currentWorkspaceId);

  @override
  Future<Workspace> switchWorkspace(WorkspaceId workspaceId) async {
    final Workspace workspace = findWorkspace(workspaceId);

    _currentWorkspaceId = workspace.id;
    notifyListeners();
    return workspace;
  }

  @override
  Future<Workspace> createWorkspace({required String name}) async {
    final String trimmedName = requireValidTrimmedName(name);

    final Workspace workspace = Workspace(
      id: _claimCreatedWorkspaceId(),
      name: trimmedName,
      protectedFiles: defaultProtectedPatterns,
      approvalPolicy: ApprovalPolicy.neverAsk,
    );

    _workspaces = placeInIdentifierOrder(
      _workspaces,
      record: workspace,
      identify: _identifyWorkspace,
    );
    linkedContents?.grantCreatedWorkspace(workspace.id);
    notifyListeners();
    return workspace;
  }

  @override
  Future<Workspace> renameWorkspace({
    required WorkspaceId workspaceId,
    required String name,
  }) async {
    final Workspace stored = findWorkspace(workspaceId);

    return _storeChangedWorkspace(
      stored.withName(requireValidTrimmedName(name)),
    );
  }

  @override
  Future<Workspace> saveProtectedFiles({
    required WorkspaceId workspaceId,
    required List<String> patterns,
  }) async {
    final String? problem = describeProtectedFilesProblem(patterns);
    if (problem != null) {
      throw PeopleFacingRefusal(problem);
    }

    return _replaceProtectedFiles(
      workspaceId: workspaceId,
      patterns: patterns,
    );
  }

  @override
  Future<Workspace> resetProtectedFiles(WorkspaceId workspaceId) async {
    return _replaceProtectedFiles(
      workspaceId: workspaceId,
      patterns: defaultProtectedPatterns,
    );
  }

  Workspace _replaceProtectedFiles({
    required WorkspaceId workspaceId,
    required List<String> patterns,
  }) {
    final Workspace stored = findWorkspace(workspaceId);
    final Workspace changed = Workspace(
      id: stored.id,
      name: stored.name,
      protectedFiles: patterns,
      approvalPolicy: stored.approvalPolicy,
    );

    return _storeChangedWorkspace(changed);
  }

  @override
  Future<Workspace> changeApprovalPolicy({
    required WorkspaceId workspaceId,
    required ApprovalPolicy approvalPolicy,
  }) async {
    final Workspace stored = findWorkspace(workspaceId);

    return _storeChangedWorkspace(stored.withApprovalPolicy(approvalPolicy));
  }

  Workspace _storeChangedWorkspace(Workspace changed) {
    _workspaces = replaceRecord(
      _workspaces,
      matches: (Workspace workspace) => workspace.id == changed.id,
      replacement: changed,
    );
    notifyListeners();
    return changed;
  }

  @override
  Future<void> deleteWorkspace(WorkspaceId workspaceId) async {
    final Workspace deleted = findWorkspace(workspaceId);
    linkedContents?.refuseOutsiderDevice(deleted.id);
    if (_workspaces.length == 1) {
      throw PeopleFacingRefusal(_lastWorkspaceProblem);
    }
    linkedContents?.refuseRunningWork(deleted);

    _workspaces = removeRecord(
      _workspaces,
      matches: (Workspace workspace) => workspace.id == workspaceId,
    );
    if (_currentWorkspaceId == workspaceId) {
      _currentWorkspaceId = _workspaces.first.id;
    }
    await linkedContents?.removeContents(
      deletedWorkspaceId: workspaceId,
      remainingWorkspaceIds: <WorkspaceId>{
        for (final Workspace workspace in _workspaces) workspace.id,
      },
    );
    notifyListeners();
  }

  @override
  AppServerStatus findAppServerStatus() => _appServerStatus;

  @override
  Future<AppServerStatus> retryAppServer() async {
    _appServerStatus = AppServerStatus(
      address: _appServerStatus.address,
      state: AppServerState.online,
      lastConnectedAt: _clock.now(),
      retryInterval: _appServerStatus.retryInterval,
    );
    notifyListeners();
    return _appServerStatus;
  }

  @override
  AppServerGroup findAppServerGroup() => _appServerGroup;

  @override
  void refreshAppServerGroup() {
    _storeAppServerGroup(groupFoundByRefresh ?? _appServerGroup);
  }

  @override
  Future<AppServerGroup> startServerBackup() async {
    return _storeAppServerGroup(
      startBackupOnThisDevice(
        group: _appServerGroup,
        currentDeviceId: _currentDeviceId,
      ),
    );
  }

  @override
  Future<AppServerGroup> stopServerBackup() async {
    return _storeAppServerGroup(
      stopBackupOnThisDevice(
        group: _appServerGroup,
        currentDeviceId: _currentDeviceId,
      ),
    );
  }

  @override
  Future<AppServerGroup> requestServerBackup(DeviceId deviceId) async {
    return _storeAppServerGroup(
      startBackupOnMachine(group: _appServerGroup, deviceId: deviceId),
    );
  }

  @override
  Future<AppServerGroup> withdrawServerBackup(DeviceId deviceId) async {
    return _storeAppServerGroup(
      stopBackupOnMachine(group: _appServerGroup, deviceId: deviceId),
    );
  }

  AppServerGroup _storeAppServerGroup(AppServerGroup changed) {
    _appServerGroup = changed;
    notifyListeners();
    return changed;
  }

  WorkspaceId _claimCreatedWorkspaceId() {
    WorkspaceId candidate;
    do {
      _createdWorkspaceCount += 1;
      candidate = WorkspaceId(
        '$_createdWorkspacePrefix$_createdWorkspaceCount',
      );
    } while (_isListed(candidate));
    return candidate;
  }

  bool _isListed(WorkspaceId workspaceId) {
    return _workspaces.any(
      (Workspace workspace) => workspace.id == workspaceId,
    );
  }
}
