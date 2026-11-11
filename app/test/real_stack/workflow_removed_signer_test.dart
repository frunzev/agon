import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/bridge/codecs/approval_values.dart'
    as node;
import 'package:agent_orchestration/bridge/codecs/device_values.dart' as node;
import 'package:agent_orchestration/bridge/codecs/workflow_values.dart'
    as node;
import 'package:agent_orchestration/bridge/codecs/workflow_views.dart' as node;
import 'package:agent_orchestration/bridge/codecs/workspace_values.dart'
    as node;
import 'package:agent_orchestration/bridge/commands/workflow_commands.dart'
    as node;
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/screens/shared/action_refusal.dart';

import 'support/real_stack.dart';
import 'support/stack_navigation.dart';
import 'support/stack_signers.dart';
import 'support/stack_waiting.dart';
import 'support/workflow_node_steps.dart';
import 'support/workflow_screen_steps.dart';

const String _workflowName = 'signed-elsewhere';
const String _stepName = 'plan';
const String _stepTask = 'Read the code and write a short plan.';
const WorkflowAgentId _stepId = WorkflowAgentId(
  '00000000-0000-0000-0000-000000000031',
);
const String _discardLabel = 'Discard change';
const String _signLabel = 'Sign change';
const String _closeLabel = 'Close';
const String _discardRefusalTitle = 'Discard change did not work';
const String _signAgainWord = 'sign';
const String _signedVersionWords = 'signed version';

Future<node.WorkflowView> _createWorkflowOnNode(
  WidgetTester tester,
  RealStack stack,
) {
  final node.WorkflowAgent step = node.WorkflowAgent(
    id: _stepId,
    name: _stepName,
    stepKind: node.StepKind.agent,
    kind: node.AgentKind.claudeCode,
    task: _stepTask,
    runsOn: const node.AnyFreeRunner(),
    skills: const <SkillId>[],
    usesAutomaticSkills: false,
    approvalPolicy: node.ApprovalPolicy.neverAsk,
    position: node.CanvasPosition(horizontal: 0, vertical: 0),
  );
  final node.CreateWorkflowCommand command = node.CreateWorkflowCommand(
    workspaceId: stack.homeWorkspaceId,
    workflowName: _workflowName,
    availability: const node.AllWorkspaces(),
    agents: <node.WorkflowAgent>[step],
    connections: const <node.AgentConnection>[],
  );
  return askNode(tester, () => stack.channel.execute(command));
}

Finder _findRefusalText(String text) {
  return find.descendant(
    of: find.byType(ActionRefusalDialog),
    matching: find.textContaining(text),
  );
}

void main() {
  testWidgets(
    'test_workflow_change_property_a_removed_signers_version_is_signed_again',
    (WidgetTester tester) async {
      final RealStack stack = await RealStack.openWithAccount(tester);
      final node.WorkflowView created = await _createWorkflowOnNode(
        tester,
        stack,
      );
      final WorkflowId workflowId = created.workflow.id;
      final PairedSigner signer = await startPairedSigner(
        tester,
        stack: stack,
      );
      await askNode(tester, () => signer.signWorkflow(workflowId));
      await revokeDeviceOnNode(
        tester,
        stack: stack,
        deviceId: signer.deviceId,
      );
      await waitUntilNodeAgrees(
        tester,
        description: 'the removed signer no longer vouching for it',
        check: () => hasSignatureState(
          stack,
          workflowId: workflowId,
          state: node.SignatureState.changedNotSigned,
        ),
      );

      await openWorkflowsSection(tester);
      await openWorkflowRow(
        tester,
        workflowName: _workflowName,
        signatureLabel: changedNotSignedLabel,
        expected: find.text(_discardLabel),
      );
      await tapWhenShown(tester, find.text(_discardLabel));
      await waitUntilShown(tester, find.text(_discardRefusalTitle));
      expect(_findRefusalText(_signedVersionWords), findsOneWidget);
      expect(_findRefusalText(_signAgainWord), findsWidgets);
      await tapWhenShown(tester, find.text(_closeLabel));
      await waitUntilGone(tester, find.text(_discardRefusalTitle));
      expect(find.text(_signLabel), findsOneWidget);

      await tapWhenShown(tester, find.text(_signLabel));
      await waitUntilGone(tester, find.text(_discardLabel));
      await waitUntilShown(tester, findPageTitle(workflowsTitle));
      await waitUntilShown(tester, find.text(signedLabel));

      final node.WorkflowView resigned = await askNode(
        tester,
        () => fetchWorkflowView(stack, workflowId),
      );
      expect(resigned.signatureState, node.SignatureState.signed);
      expect(resigned.workflow.signature?.signedBy, stack.appDeviceId);
      expect(resigned.document, created.document);
      await stack.close(tester);
    },
    skip: findRealStackSkipReason() != null,
    timeout: realStackTimeout,
  );
}
