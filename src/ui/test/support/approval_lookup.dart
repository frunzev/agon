import 'package:agent_orchestration/data/models/approval.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/repository/approval_repository.dart';
import 'package:agent_orchestration/data/repository/record_not_found.dart';

const String _approvalKind = 'approval request';

ApprovalRequest buildUnlistedApproval(ApprovalId approvalId) {
  return ApprovalRequest(
    id: approvalId,
    runId: null,
    action: const DeployAction(target: 'nowhere'),
    requestedBy: const DeviceId('nobody'),
    requestedAt: DateTime.utc(2026),
    decision: null,
  );
}

extension ApprovalLookup on ApprovalRepository {
  ApprovalRequest findShownApproval(ApprovalId approvalId) {
    for (final ApprovalRequest request in listApprovals()) {
      if (request.id == approvalId) {
        return request;
      }
    }
    return buildUnlistedApproval(approvalId);
  }

  ApprovalRequest findApproval(ApprovalId approvalId) {
    return findRecord(
      listApprovals(),
      matches: (ApprovalRequest request) => request.id == approvalId,
      kind: _approvalKind,
      identifier: approvalId.value,
    );
  }
}
