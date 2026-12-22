import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/bridge/codecs/workflow_views.dart' as node;

import 'real_stack.dart';
import 'workflow_node_steps.dart';

typedef SignedDraft = ({node.WorkflowView drafted, node.WorkflowView signed});

Future<node.WorkflowView> draftWorkflowOnNewStage(
  WidgetTester tester, {
  required RealStack stack,
  required String workflowName,
}) async {
  final DraftingStage stage = await prepareDraftingStage(tester, stack: stack);
  final node.WorkflowView drafted = await draftWorkflowOnNode(
    tester,
    stack: stack,
    stage: stage,
    workflowName: workflowName,
  );
  return drafted;
}

Future<SignedDraft> draftAndSignWorkflowOnNewStage(
  WidgetTester tester, {
  required RealStack stack,
  required String workflowName,
}) async {
  final node.WorkflowView drafted = await draftWorkflowOnNewStage(
    tester,
    stack: stack,
    workflowName: workflowName,
  );
  final node.WorkflowView signed = await signWorkflowOnNode(
    tester,
    stack: stack,
    workflowId: drafted.workflow.id,
  );
  return (drafted: drafted, signed: signed);
}
