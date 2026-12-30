import 'dart:io';
import 'dart:math';

import 'package:agent_orchestration/features/tasks/approve_request/approval_dialog.dart';
import 'package:agent_orchestration/shared/bridge/codecs/approval_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/run_values.dart'
    as node;
import 'package:flutter_test/flutter_test.dart';

import '../support/random_inputs.dart';
import 'support/real_stack.dart';
import 'support/runner_device.dart';
import 'support/runner_stacks.dart';
import 'support/stack_approvals.dart';
import 'support/stack_navigation.dart';
import 'support/stack_waiting.dart';
import 'support/task_steps.dart';

const String _approvalsTitle = 'Approvals';
const String _reviewLabel = 'Review';
const String _approveCommandLabel = 'Approve command';
const String _noApprovalsText = 'No approvals waiting';
const String _commandFileName = 'command.txt';
const String _deniedReply = 'went on without the command';
const int _nameNumbers = 100000;

typedef _DecisionCase = ({
  node.ApprovalDecision decision,
  String buttonLabel,
  String agentReply,
});

const List<_DecisionCase> _decisionCases = <_DecisionCase>[
  (
    decision: node.ApprovalDecision.approved,
    buttonLabel: _approveCommandLabel,
    agentReply: agentFinishedReply,
  ),
  (
    decision: node.ApprovalDecision.denied,
    buttonLabel: denyDecisionLabel,
    agentReply: _deniedReply,
  ),
];

Future<void> _startAskingTask(
  WidgetTester tester, {
  required RealStack stack,
  required RunnerDevice runner,
  required String title,
  required String command,
}) async {
  File('${runner.recordsDirectory.path}/$_commandFileName')
      .writeAsStringSync(command);
  await startNewTaskNow(
    tester,
    stack: stack,
    title: title,
    details: 'It changes the database.',
  );
  await waitUntilRunStatus(
    tester,
    stack: stack,
    title: title,
    status: node.RunStatus.waitingForApproval,
  );
}

Future<void> _decideFromApprovalsPage(
  WidgetTester tester, {
  required String title,
  required String command,
  required String buttonLabel,
}) async {
  await openRailSection(
    tester,
    label: _approvalsTitle,
    pageTitle: _approvalsTitle,
  );
  await waitUntilShown(tester, find.textContaining(command));
  await tapAndWait(
    tester,
    find.text(_reviewLabel),
    expected: findPageTitle(title),
  );
  await waitUntilShown(tester, find.text(command));
  await tapWhenShown(tester, find.text(buttonLabel));
  await waitUntilGone(tester, find.text(buttonLabel));
}

void main() {
  testWidgets(
    'test_command_approvals_property_a_command_runs_only_when_approved',
    (WidgetTester tester) async {
      final Random random = seededRandom(8103);
      final (:RealStack stack, :RunnerDevice runner) =
          await openStackWithReadOnlyRunner(tester);
      await askBeforeCommandsInHomeWorkspace(tester, stack: stack);

      final List<_DecisionCase> shuffledCases = <_DecisionCase>[
        ..._decisionCases,
      ]..shuffle(random);
      for (final _DecisionCase decisionCase in shuffledCases) {
        final String buttonLabel = decisionCase.buttonLabel;
        final String title = 'Ask before the command, then $buttonLabel';
        final String traceName = 'trace-${random.nextInt(_nameNumbers)}';
        final String command = 'touch $traceName';
        await _startAskingTask(
          tester,
          stack: stack,
          runner: runner,
          title: title,
          command: command,
        );
        expect(runner.hasRecord(traceName), isFalse);

        await _decideFromApprovalsPage(
          tester,
          title: title,
          command: command,
          buttonLabel: buttonLabel,
        );
        await waitUntilRunStatus(
          tester,
          stack: stack,
          title: title,
          status: node.RunStatus.done,
        );
        await waitUntilShown(tester, find.text(decisionCase.agentReply));

        final bool isApproved =
            decisionCase.decision == node.ApprovalDecision.approved;
        expect(runner.hasRecord(traceName), isApproved);
        expect((await listNodeApprovals(tester, stack)).waitingCount, 0);
      }

      await openRailSection(
        tester,
        label: _approvalsTitle,
        pageTitle: _approvalsTitle,
      );
      await waitUntilShown(tester, find.text(_noApprovalsText));
      await stack.close(tester);
    },
    skip: findRealStackSkipReason() != null,
    timeout: realStackTimeout,
  );
}
