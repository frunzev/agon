import 'package:agent_orchestration/features/tasks/run_task/task_run_screen.dart';
import 'package:agent_orchestration/features/workflows/design_workflow/workflow_detail_screen.dart';
import 'package:agent_orchestration/features/workflows/design_workflow/workflow_quick_start.dart';
import 'package:agent_orchestration/shared/bridge/codecs/task_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/task_views.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/workflow_views.dart'
    as node;
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:agent_orchestration/shared/widgets/code_block.dart';
import 'package:flutter_test/flutter_test.dart';

import 'support/real_stack.dart';
import 'support/signed_workflows.dart';
import 'support/stack_catalog.dart';
import 'support/stack_navigation.dart';
import 'support/stack_waiting.dart';
import 'support/task_steps.dart';
import 'support/workflow_node_steps.dart';
import 'support/workflow_screen_steps.dart';

const String _workflowName = 'signed-plan';
const String _projectName = 'site';
const String _repositoryAddress = 'github.com/example/site';

Future<node.WorkflowView> _openSignedWorkflow(
  WidgetTester tester, {
  required RealStack stack,
  required Finder expected,
}) async {
  final SignedWorkflow signedWorkflow = await createAndSignWorkflow(
    tester,
    stack: stack,
    workflowName: _workflowName,
  );

  await openWorkflowsSection(tester);
  await openWorkflowRow(
    tester,
    workflowName: _workflowName,
    signatureLabel: signedLabel,
    expected: expected,
  );
  return signedWorkflow.created;
}

void main() {
  testWidgets(
    'test_workflow_detail_property_shows_the_signed_node_version',
    (WidgetTester tester) async {
      final RealStack stack = await RealStack.openWithAccount(tester);
      final node.WorkflowView created = await _openSignedWorkflow(
        tester,
        stack: stack,
        expected: find.text(startNowLabel),
      );
      await waitUntilGone(tester, findPageTitle(workflowsTitle));

      final node.WorkflowView listed = await askNode(
        tester,
        () => fetchWorkflowView(stack, created.workflow.id),
      );
      final AppButton startNow = tester.widget<AppButton>(
        find.widgetWithText(AppButton, startNowLabel),
      );
      expect(listed.signatureState, node.SignatureState.signed);
      expect(listed.workflow.signature?.signedBy, stack.appDeviceId);
      expect(findPageTitle(_workflowName), findsOneWidget);
      expect(find.textContaining('signed on $appDeviceName'), findsOneWidget);
      expect(startNow.onPressed, isNotNull);
      expect(listed.agentNames, <String>[plannerAgentName]);
      for (final String agentName in listed.agentNames) {
        expect(find.text(agentName), findsWidgets);
      }
      await tapAndWait(
        tester,
        find.text(showSourceLabel),
        expected: find.byType(CodeBlock),
      );
      expect(readShownCodeLines(tester), splitDocument(listed.document));
      await stack.close(tester);
    },
    skip: findRealStackSkipReason() != null,
    timeout: realStackTimeout,
  );

  testWidgets(
    'test_start_now_property_starts_a_node_task_running_the_workflow',
    (WidgetTester tester) async {
      final RealStack stack = await RealStack.openWithAccount(tester);
      await createProjectOnNode(
        tester,
        stack: stack,
        projectName: _projectName,
        repositoryAddress: _repositoryAddress,
      );
      final node.WorkflowView created = await _openSignedWorkflow(
        tester,
        stack: stack,
        expected: find.text(startNowLabel),
      );
      const String startedTitle = '$quickStartTitleStart$_workflowName';

      await tapAndWait(
        tester,
        find.text(startNowLabel),
        expected: find.byType(TaskRunScreen),
      );

      final node.TaskView? started = await askNode(
        tester,
        () => findNodeTask(stack, startedTitle),
      );
      final node.TaskDoer? startedDoer = started?.task.doer;
      expect(startedDoer, isA<node.WorkflowDoer>());
      expect(
        (startedDoer! as node.WorkflowDoer).workflowId,
        created.workflow.id,
      );
      await stack.close(tester);
    },
    skip: findRealStackSkipReason() != null,
    timeout: realStackTimeout,
  );
}
