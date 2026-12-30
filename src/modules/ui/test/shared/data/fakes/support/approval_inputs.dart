import 'dart:math';

import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';

import '../../../../support/random_inputs.dart';

ApprovalRequest randomPendingApproval(Random random) {
  return ApprovalRequest(
    id: const ApprovalId('waiting'),
    runId: null,
    action: DeployAction(target: randomText(random)),
    requestedBy: DeviceId(randomText(random)),
    requestedAt: randomUtcMoment(random),
    decision: null,
  );
}
