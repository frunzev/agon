import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:flutter/foundation.dart';

abstract interface class ApprovalRepository implements Listenable {
  List<ApprovalRequest> listApprovals();

  List<ApprovalRequest> listPendingApprovals();

  Future<ApprovalRequest> decideApproval(
    ApprovalRequest shown,
    ApprovalDecision decision,
  );
}
