import 'package:agent_orchestration/data/models/approval.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/repository/approval_repository.dart';
import 'package:agent_orchestration/data/repository/record_not_found.dart';

const String _approvalKind = 'approval request';

extension ApprovalLookup on ApprovalRepository {
  ApprovalRequest findApproval(ApprovalId approvalId) {
    return findRecord(
      listApprovals(),
      matches: (ApprovalRequest request) => request.id == approvalId,
      kind: _approvalKind,
      identifier: approvalId.value,
    );
  }
}
