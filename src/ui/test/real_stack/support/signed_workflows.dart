import 'package:agent_orchestration/bridge/codecs/workflow_views.dart' as node;
import 'package:flutter_test/flutter_test.dart';

import 'real_stack.dart';
import 'workflow_node_steps.dart';

typedef SignedWorkflow = ({
  node.WorkflowView created,
  node.WorkflowView signed,
});

Future<SignedWorkflow> createAndSignWorkflow(
  WidgetTester tester, {
  required RealStack stack,
  required String workflowName,
}) async {
  final node.WorkflowView created = await createWorkflowOnNode(
    tester,
    stack: stack,
    workflowName: workflowName,
  );
  final node.WorkflowView signed = await signWorkflowOnNode(
    tester,
    stack: stack,
    workflowId: created.workflow.id,
  );
  return (created: created, signed: signed);
}
