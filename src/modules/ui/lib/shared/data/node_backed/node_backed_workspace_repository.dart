import 'package:agent_orchestration/shared/bridge/codecs/account_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/change_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/server_group_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/workspace_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/commands/account_commands.dart';
import 'package:agent_orchestration/shared/bridge/commands/backup_request_commands.dart';
import 'package:agent_orchestration/shared/bridge/commands/deletion_commands.dart';
import 'package:agent_orchestration/shared/bridge/commands/device_commands.dart';
import 'package:agent_orchestration/shared/bridge/commands/node_command.dart';
import 'package:agent_orchestration/shared/bridge/node/node_command_channel.dart';
import 'package:agent_orchestration/shared/data/clock.dart';
import 'package:agent_orchestration/shared/data/models/app_server_group.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';
import 'package:agent_orchestration/shared/data/node_backed/identifier_order.dart';
import 'package:agent_orchestration/shared/data/node_backed/mapping.dart';
import 'package:agent_orchestration/shared/data/node_backed/workspace_loading.dart';
import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/shared/data/repository/workspace_lookups.dart';
import 'package:agent_orchestration/shared/data/repository/workspace_repository.dart';
import 'package:agent_orchestration/shared/data/rules/record_lists.dart';
import 'package:agent_orchestration/shared/data/rules/trimmed_names.dart';
import 'package:agent_orchestration/shared/data/workspace_choice_store.dart';
import 'package:flutter/foundation.dart';

const Set<node.ChangeArea> _workspaceAreas = <node.ChangeArea>{
  node.ChangeArea.account,
  node.ChangeArea.workspaces,
  node.ChangeArea.serverGroup,
};

final class NodeBackedWorkspaceRepository extends ChangeNotifier
    with WorkspaceLookups
    implements WorkspaceRepository, NodeSynchronized {
  NodeBackedWorkspaceRepository({
    required NodeCommandChannel channel,
    required Clock clock,
    required Duration retryInterval,
    required WorkspaceChoiceStore choiceStore,
  }) : _channel = channel,
       _clock = clock,
       _retryInterval = retryInterval,
       _choiceStore = choiceStore;

  final NodeCommandChannel _channel;
  final Clock _clock;
  final Duration _retryInterval;
  final WorkspaceChoiceStore _choiceStore;
  final FetchSequence _fetches = FetchSequence();
  List<Workspace> _workspaces = const <Workspace>[];
  WorkspaceId? _chosenWorkspaceId;
  AppServerStatus? _appServerStatus;
  AppServerGroup? _appServerGroup;

  @override
  Future<void> load() async {
    final int fetch = _fetches.startFetch();
    final node.StatusView status = await executeNodeCommand(
      _channel,
      const StatusCommand(),
    );
    final List<Workspace> workspaces = await loadWorkspacesFromNode(
      channel: _channel,
      status: status,
    );
    final WorkspaceId? rememberedWorkspaceId = await _choiceStore
        .readChosenWorkspaceId();
    if (!_fetches.acceptIfNewest(fetch)) {
      if (_fetches.isLatestFetch(fetch)) {
        await load();
      }
      return;
    }

    _workspaces = workspaces;
    _chosenWorkspaceId ??= rememberedWorkspaceId;
    _appServerStatus = mapAppServerStatusFromNode(
      status,
      previous: _appServerStatus,
      observedAt: _clock.now(),
      retryInterval: _retryInterval,
    );
    _appServerGroup = mapAppServerGroupFromNode(status.appServers);
    notifyListeners();
  }

  @override
  Future<void> applyChange(node.ChangeTopic topic) async {
    if (isChangeInAreas(topic, _workspaceAreas)) {
      await load();
    }
  }

  @override
  List<Workspace> get storedWorkspaces => _workspaces;

  @override
  Workspace currentWorkspace() {
    if (_workspaces.isEmpty) {
      throw PeopleFacingRefusal('This device has no workspace yet');
    }

    for (final Workspace workspace in _workspaces) {
      if (workspace.id == _chosenWorkspaceId) {
        return workspace;
      }
    }
    return _workspaces.first;
  }

  @override
  Future<Workspace> switchWorkspace(WorkspaceId workspaceId) async {
    final Workspace workspace = findWorkspace(workspaceId);

    await _choiceStore.saveChosenWorkspaceId(workspace.id);
    _chosenWorkspaceId = workspace.id;
    notifyListeners();
    return workspace;
  }

  @override
  Future<Workspace> createWorkspace({required String name}) async {
    final String trimmedName = requireValidTrimmedName(name);

    return await _storeWorkspaceFromNode(
      CreateWorkspaceCommand(workspaceName: trimmedName),
    );
  }

  @override
  Future<Workspace> renameWorkspace({
    required WorkspaceId workspaceId,
    required String name,
  }) async {
    final Workspace known = findWorkspace(workspaceId);

    return await _storeWorkspaceFromNode(
      RenameWorkspaceCommand(
        workspaceId: known.id,
        workspaceName: requireValidTrimmedName(name),
      ),
    );
  }

  @override
  Future<Workspace> saveProtectedFiles({
    required WorkspaceId workspaceId,
    required List<String> patterns,
  }) {
    return _storeWorkspaceFromNode(
      SetProtectedFilesCommand(workspaceId: workspaceId, patterns: patterns),
    );
  }

  @override
  Future<Workspace> resetProtectedFiles(WorkspaceId workspaceId) {
    return _storeWorkspaceFromNode(
      ResetProtectedFilesCommand(workspaceId: workspaceId),
    );
  }

  @override
  Future<Workspace> changeApprovalPolicy({
    required WorkspaceId workspaceId,
    required ApprovalPolicy approvalPolicy,
  }) async {
    final Workspace known = findWorkspace(workspaceId);

    return await _storeWorkspaceFromNode(
      ChangeWorkspaceApprovalPolicyCommand(
        workspaceId: known.id,
        approvalPolicy: approvalPolicy,
      ),
    );
  }

  Future<Workspace> _storeWorkspaceFromNode(
    NodeCommand<node.Workspace> command,
  ) async {
    final int change = _fetches.startLocalChange();
    final node.Workspace stored = await executeNodeCommand(_channel, command);
    final Workspace workspace = mapWorkspaceFromNode(stored);

    _fetches.finishLocalChange(change, reloadWhenOvertaken: load);
    _workspaces = placeInIdentifierOrder(
      _workspaces,
      record: workspace,
      identify: (Workspace listed) => listed.id.value,
    );
    notifyListeners();
    return workspace;
  }

  @override
  Future<void> deleteWorkspace(WorkspaceId workspaceId) async {
    final bool isCurrent = currentWorkspace().id == workspaceId;
    final int change = _fetches.startLocalChange();
    await executeNodeCommand(
      _channel,
      DeleteWorkspaceCommand(workspaceId: workspaceId),
    );

    _fetches.finishLocalChange(change, reloadWhenOvertaken: load);
    _workspaces = removeRecord(
      _workspaces,
      matches: (Workspace workspace) => workspace.id == workspaceId,
    );
    if (_workspaces.isEmpty) {
      await load();
      return;
    }
    if (isCurrent) {
      await switchWorkspace(_workspaces.first.id);
      return;
    }
    notifyListeners();
  }

  @override
  AppServerStatus findAppServerStatus() {
    final AppServerStatus? status = _appServerStatus;
    if (status == null) {
      throw PeopleFacingRefusal('This device has no app server yet');
    }
    return status;
  }

  @override
  Future<AppServerStatus> retryAppServer() async {
    final AppServerStatus previous = findAppServerStatus();
    final int change = _fetches.startLocalChange();
    final node.ServerHealthView health = await executeNodeCommand(
      _channel,
      const RetryServerCommand(),
    );
    final AppServerStatus next = applyServerHealthFromNode(previous, health);

    _fetches.finishLocalChange(change, reloadWhenOvertaken: load);
    _appServerStatus = next;
    notifyListeners();
    return next;
  }

  @override
  AppServerGroup findAppServerGroup() {
    final AppServerGroup? group = _appServerGroup;
    if (group == null) {
      throw PeopleFacingRefusal(
        'This device has not loaded its app servers yet',
      );
    }
    return group;
  }

  @override
  void refreshAppServerGroup() => startBackgroundNodeWork(load);

  @override
  Future<AppServerGroup> startServerBackup() {
    return _changeServerBackup(const StartServerBackupCommand());
  }

  @override
  Future<AppServerGroup> stopServerBackup() {
    return _changeServerBackup(const StopServerBackupCommand());
  }

  @override
  Future<AppServerGroup> requestServerBackup(DeviceId deviceId) {
    return _changeServerBackup(RequestServerBackupCommand(deviceId: deviceId));
  }

  @override
  Future<AppServerGroup> withdrawServerBackup(DeviceId deviceId) {
    return _changeServerBackup(
      WithdrawServerBackupCommand(deviceId: deviceId),
    );
  }

  Future<AppServerGroup> _changeServerBackup(
    NodeCommand<node.AppServersView> command,
  ) async {
    final int change = _fetches.startLocalChange();
    final node.AppServersView view = await executeNodeCommand(
      _channel,
      command,
    );
    final AppServerGroup group = mapAppServerGroupFromNode(view);

    _fetches.finishLocalChange(change, reloadWhenOvertaken: load);
    _appServerGroup = group;
    notifyListeners();
    return group;
  }
}
