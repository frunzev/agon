import 'dart:async';

import 'package:agent_orchestration/data/models/workflow.dart';

import '../../support/forwarding_workflow_repository.dart';

final class HeldReplyWorkflowRepository extends ForwardingWorkflowRepository {
  HeldReplyWorkflowRepository({required super.stored});

  final List<Completer<void>> _heldReplies = <Completer<void>>[];
  final List<Workflow> sentWorkflows = <Workflow>[];
  int savesInFlight = 0;
  int mostSavesInFlight = 0;

  int get heldReplyCount => _heldReplies.length;

  void releaseNextReply() {
    _heldReplies.removeAt(0).complete();
  }

  void refuseNextReply(Object problem) {
    _heldReplies.removeAt(0).completeError(problem);
  }

  @override
  Future<Workflow> saveWorkflow(Workflow workflow) async {
    sentWorkflows.add(workflow);
    savesInFlight += 1;
    if (savesInFlight > mostSavesInFlight) {
      mostSavesInFlight = savesInFlight;
    }

    final Completer<void> reply = Completer<void>();
    _heldReplies.add(reply);
    try {
      await reply.future;
    } finally {
      savesInFlight -= 1;
    }
    return await stored.saveWorkflow(workflow);
  }
}
