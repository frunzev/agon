import 'package:agent_orchestration/shared/bridge/codecs/workflow_views.dart'
    as node;
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/parts/action_refusal.dart';
import 'package:flutter_test/flutter_test.dart';

import 'support/real_stack.dart';
import 'support/stack_navigation.dart';
import 'support/stack_signers.dart';
import 'support/stack_waiting.dart';
import 'support/workflow_node_steps.dart';
import 'support/workflow_screen_steps.dart';

const String _workflowName = 'signed-elsewhere';
const String _discardLabel = 'Discard change';
const String _signLabel = 'Sign change';
const String _closeLabel = 'Close';
const String _discardRefusalTitle = 'Discard change did not work';
const String _signAgainWord = 'sign';
const String _signedVersionWords = 'signed version';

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
      final node.WorkflowView created = await createWorkflowOnNode(
        tester,
        stack: stack,
        workflowName: _workflowName,
      );
      final WorkflowId workflowId = created.workflow.id;
      final PairedSigner signer = await startPairedSigner(
        tester,
        stack: stack,
      );
      await askNode(tester, () => signer.signWorkflow(created));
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
