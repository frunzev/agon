import 'dart:math';

import 'package:agent_orchestration/features/tasks/answer_question/person_step_card.dart';
import 'package:agent_orchestration/shared/bridge/codecs/approval_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/device_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/run_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/workflow_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/workflow_views.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/workspace_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/commands/workflow_commands.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/node/runner_settings.dart'
    as node;
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/random_inputs.dart';
import 'support/real_stack.dart';
import 'support/stack_catalog.dart';
import 'support/stack_later_tasks.dart';
import 'support/stack_navigation.dart';
import 'support/stack_node_commands.dart';
import 'support/stack_waiting.dart';
import 'support/task_steps.dart';
import 'support/workflow_node_steps.dart';

const String _approvalsTitle = 'Approvals';
const String _workflowName = 'ask-me-first';
const String _stepName = 'check';
const WorkflowAgentId _stepId = WorkflowAgentId(
  '00000000-0000-0000-0000-000000000012',
);
const int _questionCount = 2;
const int _answerNumbers = 100000;

Future<WorkflowId> _signAskingWorkflow(
  WidgetTester tester, {
  required RealStack stack,
  required String workflowName,
  required String question,
}) async {
  final node.WorkflowView created = await executeOnNode(
    tester,
    stack: stack,
    command: node.CreateWorkflowCommand(
      workspaceId: stack.homeWorkspaceId,
      workflowName: workflowName,
      availability: const node.AllWorkspaces(),
      agents: <node.WorkflowAgent>[
        node.WorkflowAgent(
          id: _stepId,
          name: _stepName,
          stepKind: node.StepKind.person,
          kind: node.AgentKind.claudeCode,
          task: question,
          runsOn: const node.AnyFreeRunner(),
          skills: const <SkillId>[],
          usesAutomaticSkills: false,
          approvalPolicy: node.ApprovalPolicy.neverAsk,
          position: node.CanvasPosition(horizontal: 0, vertical: 0),
        ),
      ],
      connections: const <node.AgentConnection>[],
    ),
  );
  await signWorkflowOnNode(tester, stack: stack, shown: created);
  return created.workflow.id;
}

Future<void> _answer(WidgetTester tester, String answer) async {
  final Finder card = find.byType(PersonStepCard);
  await tapAndWait(
    tester,
    find.descendant(of: card, matching: find.text(sendAnswerLabel)),
    expected: find.text(emptyAnswerProblem),
  );
  await tester.enterText(
    find.descendant(of: card, matching: find.byType(TextField)),
    answer,
  );
  await tapWhenShown(
    tester,
    find.descendant(of: card, matching: find.text(sendAnswerLabel)),
  );
  await waitUntilGone(tester, card);
}

void main() {
  testWidgets(
    'test_person_step_property_the_run_goes_on_with_the_written_answer',
    (WidgetTester tester) async {
      final Random random = seededRandom(8112);
      final RealStack stack = await RealStack.openWithAccount(tester);
      await createLocalProject(
        tester,
        stack: stack,
        agentAccess: node.AgentAccess.readOnly,
      );

      for (int i = 0; i < _questionCount; i += 1) {
        final String question =
            'Is build ${random.nextInt(_answerNumbers)} ok?';
        final String answer = 'yes, take ${random.nextInt(_answerNumbers)}';
        final String title = 'Release $i';
        final WorkflowId workflowId = await _signAskingWorkflow(
          tester,
          stack: stack,
          workflowName: '$_workflowName-$i',
          question: question,
        );
        await startTaskAndOpenIt(
          tester,
          stack: stack,
          task: buildAgentTask(
            stack: stack,
            projectId: findOnlyProjectId(stack),
            title: title,
            details: 'Ask before the release.',
            doer: WorkflowDoer(workflowId),
            agentPlace: node.AgentPlace.localProcess,
          ),
        );

        await openRailSection(
          tester,
          label: _approvalsTitle,
          pageTitle: _approvalsTitle,
        );
        await waitUntilShown(tester, find.text(question));
        await _answer(tester, answer);
        await waitUntilRunStatus(
          tester,
          stack: stack,
          title: title,
          status: node.RunStatus.done,
        );
        final node.Run run = await askNode(
          tester,
          () => readLatestNodeRun(stack, title),
        );
        expect(run.steps.single.result, answer);
      }
      await stack.close(tester);
    },
    skip: findRealStackSkipReason() != null,
    timeout: realStackTimeout,
  );
}
