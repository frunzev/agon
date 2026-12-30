import 'dart:math';

import 'package:agent_orchestration/shared/data/node_backed.dart';

import 'out_of_order_replies.dart';
import 'workflow_workspace_rig.dart';

typedef HeldReplyWorkflowRig = ({
  WorkflowWorkspaceRig rig,
  OutOfOrderReplyTransport transport,
  NodeBackedWorkflowRepository repository,
});

Future<HeldReplyWorkflowRig> openHeldReplyWorkflowRig(Random random) async {
  final WorkflowWorkspaceRig rig = openWorkflowWorkspaceRig(random);
  final OutOfOrderReplyTransport transport = OutOfOrderReplyTransport(
    answer: rig.simulated.answer,
    random: random,
  );
  final NodeBackedWorkflowRepository repository = buildWorkflowRepositoryOver(
    transport: transport,
    workspaces: rig.workspaces,
  );
  await repository.load();
  transport.isHoldingReplies = true;
  return (rig: rig, transport: transport, repository: repository);
}
