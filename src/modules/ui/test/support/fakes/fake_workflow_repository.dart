import 'package:agent_orchestration/shared/data/clock.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/shared/data/repository/workflow_repository.dart';
import 'package:agent_orchestration/shared/data/repository/workspace_repository.dart';
import 'package:agent_orchestration/shared/data/rules/record_lists.dart';
import 'package:agent_orchestration/shared/data/rules/workflow_records.dart';
import 'package:flutter/foundation.dart';

import '../fakes.dart';
import '../rules/scope_cleanup.dart';
import '../rules/workflow_problems.dart';
import 'current_workspace_records.dart';
import 'fake_task_work.dart';
import 'fake_workflow_checks.dart';
import 'workflow_signed_content.dart';

const String _createdWorkflowPrefix = 'created-workflow-';
const String _noSignedVersionProblem = 'the workflow has no signed version';

final class FakeWorkflowRepository extends ChangeNotifier
    implements WorkflowRepository {
  FakeWorkflowRepository({
    required List<Workflow> workflows,
    required List<WorkflowChange> changes,
    required Clock clock,
    required DeviceId currentDeviceId,
    required WorkspaceRepository workspaceRepository,
  }) : _workflows = List<Workflow>.unmodifiable(workflows),
       _changes = List<WorkflowChange>.unmodifiable(changes),
       _clock = clock,
       _currentDeviceId = currentDeviceId,
       _signedVersions = collectSignedVersions(workflows),
       _workspaceRepository = workspaceRepository {
    refuseDuplicateWorkflowRecords(workflows: workflows, changes: changes);
    _workspaceRepository.addListener(notifyListeners);
  }

  final Clock _clock;
  final DeviceId _currentDeviceId;
  final WorkspaceRepository _workspaceRepository;
  final Map<WorkflowId, Workflow> _signedVersions;
  int _createdWorkflowCount = 0;
  List<Workflow> _workflows;
  List<WorkflowChange> _changes;
  FakeTaskWork? _taskWork;
  FakeApprovalRepository? _approvalRepository;

  void linkWork({
    required FakeTaskWork taskWork,
    required FakeApprovalRepository approvalRepository,
  }) {
    _taskWork = taskWork;
    _approvalRepository = approvalRepository;
  }

  @override
  List<Workflow> listWorkflows() {
    return listRecordsInCurrentWorkspace(
      records: _workflows,
      workspaceRepository: _workspaceRepository,
      readWorkspaceScope: (Workflow workflow) => workflow.availability,
    );
  }

  @override
  Workflow findWorkflow(WorkflowId workflowId) {
    return findWorkflowIn(listWorkflows(), workflowId);
  }

  Workflow findWorkflowInAnyWorkspace(WorkflowId workflowId) {
    return findWorkflowIn(_workflows, workflowId);
  }

  Workflow? findSignedVersion(WorkflowId workflowId) {
    return _signedVersions[workflowId];
  }

  @override
  WorkflowChange? findPendingChange(WorkflowId workflowId) {
    return findChangeOfListed(
      changes: _changes,
      listedWorkflows: listWorkflows(),
      workflowId: workflowId,
    );
  }

  @override
  Future<Workflow> createWorkflow(Workflow unsavedWorkflow) async {
    refuseWorkflowUploadProblem(unsavedWorkflow);

    final Workflow created = Workflow(
      id: _claimCreatedWorkflowId(),
      name: unsavedWorkflow.name,
      availability: unsavedWorkflow.availability,
      agents: unsavedWorkflow.agents,
      connections: unsavedWorkflow.connections,
      signature: null,
    );

    _workflows = appendRecord(_workflows, created);
    notifyListeners();
    return created;
  }

  @override
  Future<Workflow> saveWorkflow(Workflow workflow) async {
    return _storeEdit(workflow);
  }

  @override
  Future<Workflow> signWorkflow(Workflow shown) async {
    final WorkflowId workflowId = shown.id;
    final Workflow workflow = findWorkflow(workflowId);
    refuseWorkflowProblem(workflow, describeWorkflowProblem(workflow));

    final Workflow signed = workflow.withSignature(
      signFakeWorkflow(
        workflow: workflow,
        pendingChange: findPendingChange(workflowId),
        signedBy: _currentDeviceId,
        signedAt: _clock.now(),
      ),
    );

    _storeWorkflow(signed);
    _signedVersions[workflowId] = signed;
    _removeChange(workflowId);
    notifyListeners();
    return signed;
  }

  @override
  Future<Workflow> discardChange(WorkflowId workflowId) async {
    refuseMissingChange(findPendingChange(workflowId), workflowId);
    final Workflow? signedVersion = _signedVersions[workflowId];
    if (signedVersion == null) {
      throw PeopleFacingRefusal(_noSignedVersionProblem);
    }

    _storeWorkflow(signedVersion);
    _removeChange(workflowId);
    notifyListeners();
    return signedVersion;
  }

  @override
  Future<void> deleteWorkflow(WorkflowId workflowId) async {
    final Workflow workflow = findWorkflowInAnyWorkspace(workflowId);
    if (_isInUse(workflowId)) {
      throw PeopleFacingRefusal(
        'the workflow ${workflow.name} is still used by a job or a task to do; '
        'delete that one first',
      );
    }

    _removeWorkflows(<WorkflowId>{workflowId});
  }

  void forgetUnseenWorkflows(Set<WorkspaceId> remainingWorkspaceIds) {
    final Set<WorkflowId> unseenWorkflowIds = <WorkflowId>{};
    for (final Workflow workflow in _workflows) {
      final bool isUnseen = isSeenInNoWorkspace(
        workflow.availability,
        remainingWorkspaceIds,
      );
      if (isUnseen && !_isInUse(workflow.id)) {
        unseenWorkflowIds.add(workflow.id);
      }
    }

    _removeWorkflows(unseenWorkflowIds);
  }

  @override
  void dispose() {
    _workspaceRepository.removeListener(notifyListeners);
    super.dispose();
  }

  Workflow _storeEdit(Workflow edited) {
    final Workflow stored = findWorkflow(edited.id);
    refuseWorkflowUploadProblem(edited);

    final Workflow kept = edited.withSignature(stored.signature);
    _changes = recordUnsignedEdit(
      changes: _changes,
      stored: stored,
      edited: kept,
      changedBy: _currentDeviceId,
      changedAt: _clock.now(),
    );
    _storeWorkflow(kept);
    notifyListeners();
    return kept;
  }

  WorkflowId _claimCreatedWorkflowId() {
    WorkflowId candidate;
    do {
      _createdWorkflowCount += 1;
      candidate = WorkflowId('$_createdWorkflowPrefix$_createdWorkflowCount');
    } while (_workflows.any((Workflow listed) => listed.id == candidate));
    return candidate;
  }

  void _storeWorkflow(Workflow workflow) {
    _workflows = replaceRecord(
      _workflows,
      matches: (Workflow candidate) => candidate.id == workflow.id,
      replacement: workflow,
    );
  }

  bool _isInUse(WorkflowId workflowId) {
    return _taskWork?.isWorkflowInUse(workflowId) ?? false;
  }

  void _removeWorkflows(Set<WorkflowId> workflowIds) {
    _workflows = removeRecord(
      _workflows,
      matches: (Workflow workflow) => workflowIds.contains(workflow.id),
    );
    for (final WorkflowId workflowId in workflowIds) {
      _removeChange(workflowId);
      _approvalRepository?.forgetSigningRequests(workflowId);
    }
    notifyListeners();
  }

  void _removeChange(WorkflowId workflowId) {
    _changes = removeRecord(
      _changes,
      matches: (WorkflowChange change) => change.workflowId == workflowId,
    );
  }
}
