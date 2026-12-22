import 'package:flutter/foundation.dart';

import 'package:agent_orchestration/bridge/codecs/change_values.dart' as node;
import 'package:agent_orchestration/bridge/codecs/workflow_views.dart' as node;
import 'package:agent_orchestration/bridge/commands/deletion_commands.dart';
import 'package:agent_orchestration/bridge/commands/drafting_commands.dart';
import 'package:agent_orchestration/bridge/commands/workflow_commands.dart';
import 'package:agent_orchestration/bridge/node/node_command_channel.dart';
import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/fakes/fake_workflow_checks.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/data/models/workflow_draft.dart';
import 'package:agent_orchestration/data/node_backed.dart';
import 'package:agent_orchestration/data/node_backed/mapping.dart';
import 'package:agent_orchestration/data/node_backed/workspace_listing.dart';
import 'package:agent_orchestration/data/repository/workflow_change_requests.dart';
import 'package:agent_orchestration/data/repository/workflow_repository.dart';
import 'package:agent_orchestration/data/repository/workspace_repository.dart';

const Set<node.ChangeArea> _workflowAreas = <node.ChangeArea>{
  node.ChangeArea.workflows,
  node.ChangeArea.devices,
};

final class NodeBackedWorkflowRepository extends ChangeNotifier
    implements WorkflowRepository, NodeSynchronized {
  NodeBackedWorkflowRepository({
    required NodeCommandChannel channel,
    required WorkspaceRepository workspaceRepository,
    required Duration draftPollInterval,
  }) : _channel = channel,
       _workspaceRepository = workspaceRepository,
       _drafting = NodeWorkflowDrafting(
         channel: channel,
         pollInterval: draftPollInterval,
       ) {
    _workspaceRepository.addListener(_loadAfterWorkspaceChange);
  }

  final NodeCommandChannel _channel;
  final WorkspaceRepository _workspaceRepository;
  final NodeWorkflowDrafting _drafting;
  final FetchSequence _fetches = FetchSequence();
  List<Workflow> _workflows = const <Workflow>[];
  List<WorkflowChange> _changes = const <WorkflowChange>[];

  @override
  Future<void> load() async {
    final int fetch = _fetches.startFetch();
    final List<node.WorkflowView> views = await _loadViews();
    if (!_fetches.acceptIfNewest(fetch)) {
      if (_fetches.isLatestFetch(fetch)) {
        await load();
      }
      return;
    }

    _workflows = List<Workflow>.unmodifiable(<Workflow>[
      for (final node.WorkflowView view in views) mapWorkflowFromNode(view),
    ]);
    _changes = List<WorkflowChange>.unmodifiable(<WorkflowChange>[
      for (final node.WorkflowView view in views)
        ?mapPendingChangeFromNode(view),
    ]);
    notifyListeners();
  }

  @override
  Future<void> applyChange(node.ChangeTopic topic) async {
    if (isChangeInAreas(topic, _workflowAreas)) {
      await load();
    }
  }

  @override
  List<Workflow> listWorkflows() => _workflows;

  @override
  Workflow findWorkflow(WorkflowId workflowId) {
    return findWorkflowIn(_workflows, workflowId);
  }

  @override
  WorkflowChange? findPendingChange(WorkflowId workflowId) {
    return findChangeOf(_changes, workflowId);
  }

  @override
  Future<Workflow> createWorkflow(Workflow unsavedWorkflow) async {
    final int localChange = _fetches.startLocalChange();
    final node.WorkflowView created = await executeNodeCommand(
      _channel,
      CreateWorkflowCommand(
        workspaceId: _workspaceRepository.currentWorkspace().id,
        workflowName: unsavedWorkflow.name,
        availability: unsavedWorkflow.availability,
        agents: unsavedWorkflow.agents,
        connections: unsavedWorkflow.connections,
      ),
    );
    return _storeView(created, localChange);
  }

  @override
  Future<Workflow> saveWorkflow(Workflow workflow) async {
    findWorkflow(workflow.id);
    final int localChange = _fetches.startLocalChange();
    final node.WorkflowView saved = await executeNodeCommand(
      _channel,
      SaveWorkflowCommand(
        workspaceId: _workspaceRepository.currentWorkspace().id,
        workflow: workflow.withSignature(null),
      ),
    );
    return _storeView(saved, localChange);
  }

  @override
  Future<Workflow> signWorkflow(WorkflowId workflowId) async {
    findWorkflow(workflowId);
    final int localChange = _fetches.startLocalChange();
    final node.WorkflowView signed = await executeNodeCommand(
      _channel,
      SignWorkflowCommand(workflowId: workflowId),
    );
    return _storeView(signed, localChange);
  }

  @override
  Future<Workflow> discardChange(WorkflowId workflowId) async {
    refuseMissingChange(findPendingChange(workflowId), workflowId);

    final int localChange = _fetches.startLocalChange();
    final node.WorkflowView kept = await executeNodeCommand(
      _channel,
      DiscardWorkflowChangeCommand(workflowId: workflowId),
    );
    return _storeView(kept, localChange);
  }

  @override
  Future<void> deleteWorkflow(WorkflowId workflowId) async {
    final int localChange = _fetches.startLocalChange();
    await executeNodeCommand(
      _channel,
      DeleteWorkflowCommand(workflowId: workflowId),
    );

    _fetches.finishLocalChange(localChange, reloadWhenOvertaken: load);
    _workflows = removeRecord(
      _workflows,
      matches: (Workflow workflow) => workflow.id == workflowId,
    );
    _changes = removeRecord(
      _changes,
      matches: (WorkflowChange change) => change.workflowId == workflowId,
    );
    notifyListeners();
  }

  @override
  Stream<WorkflowDraftProgress> draftWorkflow(WorkflowDraft draft) async* {
    final String description = requireWorkflowDescription(draft.description);
    final DraftWorkflowCommand command = DraftWorkflowCommand(
      workspaceId: _workspaceRepository.currentWorkspace().id,
      description: description,
    );
    final int localChange = _fetches.startLocalChange();
    yield* _drafting.streamDraftProgress(
      draft: draft,
      command: command,
      storeDrafted: (node.WorkflowView view) => _storeView(view, localChange),
    );
  }

  @override
  Future<void> stopDrafting(WorkflowDraft draft) {
    return _drafting.stopDrafting(draft);
  }

  @override
  Future<Workflow> changeWorkflow(
    WorkflowId workflowId,
    String request,
    AgentKind agent,
  ) {
    return changeWorkflowAfterChecks(
      workflowId: workflowId,
      request: request,
      agent: agent,
      findWorkflow: findWorkflow,
      applyChange: _redraftWithRequest,
    );
  }

  Future<Workflow> _redraftWithRequest(
    Workflow workflow,
    String trimmedRequest,
    AgentKind agent,
  ) async {
    final WorkspaceId workspaceId = _workspaceRepository.currentWorkspace().id;
    final int localChange = _fetches.startLocalChange();
    final node.WorkflowView changed = await _drafting.redraftWorkflow(
      workspaceId: workspaceId,
      command: ChangeWorkflowCommand(
        workspaceId: workspaceId,
        workflowId: workflow.id,
        request: trimmedRequest,
        agent: agent,
      ),
    );
    return _storeView(changed, localChange);
  }

  @override
  Future<Workflow> fillAgentSettings(
    WorkflowId workflowId,
    WorkflowAgentId agentId,
  ) async {
    findWorkflow(workflowId).findAgent(agentId);

    final WorkspaceId workspaceId = _workspaceRepository.currentWorkspace().id;
    final int localChange = _fetches.startLocalChange();
    final node.WorkflowView filled = await _drafting.redraftWorkflow(
      workspaceId: workspaceId,
      command: FillAgentSettingsCommand(
        workspaceId: workspaceId,
        workflowId: workflowId,
        agentId: agentId,
      ),
    );
    return _storeView(filled, localChange);
  }

  @override
  void dispose() {
    _workspaceRepository.removeListener(_loadAfterWorkspaceChange);
    super.dispose();
  }

  void _loadAfterWorkspaceChange() {
    startBackgroundNodeWork(load);
  }

  Future<List<node.WorkflowView>> _loadViews() async {
    final WorkspaceId? workspaceId = findCurrentWorkspaceId(
      _workspaceRepository,
    );
    if (workspaceId == null) {
      return const <node.WorkflowView>[];
    }
    return await executeNodeCommand(
      _channel,
      ListWorkflowsCommand(workspaceId: workspaceId),
    );
  }

  Workflow _storeView(node.WorkflowView view, int localChange) {
    final Workflow workflow = mapWorkflowFromNode(view);
    final WorkflowChange? change = mapPendingChangeFromNode(view);

    _fetches.finishLocalChange(localChange, reloadWhenOvertaken: load);
    _workflows = placeInWorkspaceListing(
      _workflows,
      record: workflow,
      recordWorkspaces: workflow.availability,
      listedWorkspaceId: _workspaceRepository.currentWorkspace().id,
      identify: (Workflow listed) => listed.id.value,
    );
    final bool isListed = _workflows.any(
      (Workflow listed) => listed.id == workflow.id,
    );
    _changes = List<WorkflowChange>.unmodifiable(<WorkflowChange>[
      for (final WorkflowChange existing in _changes)
        if (existing.workflowId != workflow.id) existing,
      if (isListed) ?change,
    ]);
    notifyListeners();
    return workflow;
  }
}
