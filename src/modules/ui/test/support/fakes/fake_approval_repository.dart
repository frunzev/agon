import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/repository/approval_repository.dart';
import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/shared/data/repository/record_not_found.dart';
import 'package:agent_orchestration/shared/data/rules/record_lists.dart';
import 'package:flutter/foundation.dart';

import '../fakes.dart';
import '../record_changes.dart';

const String _approvalKind = 'approval request';
const List<int> _fakeSignature = <int>[0];

String _identifyApproval(ApprovalRequest request) => request.id.value;

bool _asksToSign(ApprovalRequest request, WorkflowId workflowId) {
  final ApprovalAction action = request.action;
  return action is SignWorkflowAction && action.workflowId == workflowId;
}

final class FakeApprovalRepository extends ChangeNotifier
    implements ApprovalRepository {
  FakeApprovalRepository({required List<ApprovalRequest> approvals})
    : _approvals = List<ApprovalRequest>.unmodifiable(approvals) {
    refuseDuplicateIdentifiers(
      approvals,
      identify: _identifyApproval,
      kind: _approvalKind,
    );
  }

  List<ApprovalRequest> _approvals;

  @override
  List<ApprovalRequest> listApprovals() => _approvals;

  @override
  List<ApprovalRequest> listPendingApprovals() {
    return List<ApprovalRequest>.unmodifiable(
      _approvals.where((ApprovalRequest request) => request.isPending),
    );
  }

  ApprovalRequest findApproval(ApprovalId approvalId) {
    return findRecord(
      _approvals,
      matches: (ApprovalRequest request) => request.id == approvalId,
      kind: _approvalKind,
      identifier: approvalId.value,
    );
  }

  @override
  Future<ApprovalRequest> decideApproval(
    ApprovalRequest shown,
    ApprovalDecision decision,
  ) async {
    final ApprovalId approvalId = shown.id;
    final ApprovalRequest request = findApproval(approvalId);
    if (!request.isPending) {
      throw PeopleFacingRefusal(
        'Approval ${approvalId.value} is already decided',
      );
    }

    final ApprovalRequest decided = request.withDecision(
      SignedDecision(decision: decision, signature: _fakeSignature),
    );
    _approvals = replaceRecord(
      _approvals,
      matches: (ApprovalRequest candidate) => candidate.id == approvalId,
      replacement: decided,
    );
    notifyListeners();
    return decided;
  }

  void raiseApproval(ApprovalRequest request) {
    _approvals = appendRecord(_approvals, request);
    notifyListeners();
  }

  void withdrawRequestsOf(RunId runId) {
    _approvals = List<ApprovalRequest>.unmodifiable(<ApprovalRequest>[
      for (final ApprovalRequest request in _approvals)
        if (request.runId == runId && request.isPending)
          request.asWithdrawn()
        else
          request,
    ]);
    notifyListeners();
  }

  void forgetRunApprovals(Set<RunId> removedRunIds) {
    _approvals = removeRecord(
      _approvals,
      matches: (ApprovalRequest request) =>
          removedRunIds.contains(request.runId),
    );
    notifyListeners();
  }

  void forgetSigningRequests(WorkflowId workflowId) {
    _approvals = removeRecord(
      _approvals,
      matches: (ApprovalRequest request) => _asksToSign(request, workflowId),
    );
    notifyListeners();
  }
}
