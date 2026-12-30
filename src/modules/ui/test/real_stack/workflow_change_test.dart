import 'package:agent_orchestration/shared/bridge/codecs/workflow_views.dart'
    as node;
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:flutter_test/flutter_test.dart';

import 'support/real_stack.dart';
import 'support/signed_workflows.dart';
import 'support/stack_navigation.dart';
import 'support/stack_waiting.dart';
import 'support/workflow_node_steps.dart';
import 'support/workflow_screen_steps.dart';

const String _workflowName = 'changing-plan';
const String _firstNodeTask = 'Read the code and write a short plan.';
const String _nodeTask = 'Read the code, write a plan and list the risks.';
const String _discardLabel = 'Discard change';
const String _signLabel = 'Sign change';
const String _unsignedBanner = "This version won't run until you sign it";

Future<void> _openChange(WidgetTester tester) async {
  await openWorkflowRow(
    tester,
    workflowName: _workflowName,
    signatureLabel: changedNotSignedLabel,
    expected: find.text(_discardLabel),
  );
  await waitUntilGone(tester, findPageTitle(workflowsTitle));
  expect(find.text(_unsignedBanner), findsOneWidget);
}

Future<void> _leaveChange(WidgetTester tester, String actionLabel) async {
  await tapWhenShown(tester, find.text(actionLabel));
  await waitUntilGone(tester, find.text(_discardLabel));
  await waitUntilShown(tester, findPageTitle(workflowsTitle));
  await waitUntilShown(tester, find.text(signedLabel));
}

void main() {
  testWidgets(
    'test_workflow_change_property_discard_restores_and_sign_signs',
    (WidgetTester tester) async {
      final RealStack stack = await RealStack.openWithAccount(tester);
      final SignedWorkflow signedWorkflow = await createAndSignWorkflow(
        tester,
        stack: stack,
        workflowName: _workflowName,
      );
      final WorkflowId workflowId = signedWorkflow.created.workflow.id;
      final node.WorkflowView signed = signedWorkflow.signed;

      await openWorkflowsSection(tester);
      await saveAgentTaskOnNode(
        tester,
        stack: stack,
        workflow: signed.workflow,
        agentName: plannerAgentName,
        task: _firstNodeTask,
      );
      await _openChange(tester);
      expect(find.textContaining(_firstNodeTask), findsWidgets);
      await _leaveChange(tester, _discardLabel);

      final node.WorkflowView kept = await askNode(
        tester,
        () => fetchWorkflowView(stack, workflowId),
      );
      expect(kept.signatureState, node.SignatureState.signed);
      expect(kept.changes, isEmpty);
      expect(kept.document, signed.document);
      expect(
        findNodeAgentNamed(kept.workflow, plannerAgentName).task,
        plannerAgentTask,
      );

      await saveAgentTaskOnNode(
        tester,
        stack: stack,
        workflow: kept.workflow,
        agentName: plannerAgentName,
        task: _nodeTask,
      );
      await _openChange(tester);
      expect(find.textContaining(_nodeTask), findsWidgets);
      await _leaveChange(tester, _signLabel);

      final node.WorkflowView resigned = await askNode(
        tester,
        () => fetchWorkflowView(stack, workflowId),
      );
      expect(resigned.signatureState, node.SignatureState.signed);
      expect(resigned.changes, isEmpty);
      expect(resigned.workflow.signature?.signedBy, stack.appDeviceId);
      expect(resigned.document, contains(_nodeTask));
      expect(resigned.document, isNot(signed.document));
      await stack.close(tester);
    },
    skip: findRealStackSkipReason() != null,
    timeout: realStackTimeout,
  );
}
