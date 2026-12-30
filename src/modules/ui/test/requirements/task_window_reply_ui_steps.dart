import 'package:agent_orchestration/shared/chat/chat_message_views.dart';
import 'package:agent_orchestration/shared/chat/decision_card.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/gallery/gallery_identifiers.dart';
import '../support/gallery/gallery_moments.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';
import 'live_task_world.dart';
import 'task_window_page_steps.dart';
import 'task_window_press_ui_steps.dart';
import 'task_window_ui_world.dart';

const List<TaskWindowUiStep> taskWindowReplySteps = <TaskWindowUiStep>[
  TaskWindowUiStep(
    pattern: 'the agent of {string} asks to run {string}',
    handler: _askToRun,
  ),
  TaskWindowUiStep(
    pattern: 'the request is approved',
    handler: _checkApproved,
  ),
  TaskWindowUiStep(pattern: 'the request is denied', handler: _checkDenied),
  TaskWindowUiStep(
    pattern: 'the agent of {string} gets the answer {string}',
    handler: _checkAnswer,
  ),
  TaskWindowUiStep(
    pattern: 'the chat waits for nothing more',
    handler: _checkNothingWaits,
  ),
  TaskWindowUiStep(
    pattern: 'the chat shows the message {string}',
    handler: _checkSentMessage,
  ),
];

Future<void> _askToRun(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String title, String command] = captures.texts;
  askToRun(world, title: title, command: command);
}

Future<void> _checkApproved(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async => expectDecided(world, ApprovalDecision.approved);

Future<void> _checkDenied(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async => expectDecided(world, ApprovalDecision.denied);

Future<void> _checkAnswer(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String title, String answer] = captures.texts;
  expectAnswered(world, title: title, answer: answer);
}

Future<void> _checkNothingWaits(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(find.byType(DecisionCard), findsNothing);
}

Future<void> _checkSentMessage(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async => expectSentMessage(world.tester, captures.texts.single);

void askToRun(
  TaskWindowUiWorld world, {
  required String title,
  required String command,
}) {
  world.stepStatus = StepStatus.waitingForApproval;
  world.live.approvals.raiseApproval(
    ApprovalRequest(
      id: ApprovalId('command-$title'),
      runId: identifyLiveRun(title),
      action: RunCommandAction(
        tool: 'Bash',
        summary: 'Run $command',
        command: command,
      ),
      requestedBy: GalleryDeviceIds.officeServer,
      requestedAt: galleryNow,
      decision: null,
    ),
  );
}

void expectDecided(TaskWindowUiWorld world, ApprovalDecision decision) {
  final ApprovalRequest request = world.live.approvals.listApprovals().single;
  expect(request.decision?.decision, decision);
}

void expectAnswered(
  TaskWindowUiWorld world, {
  required String title,
  required String answer,
}) {
  expect(world.live.questions.givenAnswers, <GivenAnswer>[
    (runId: identifyLiveRun(title), answer: answer),
  ]);
}

void expectSentMessage(WidgetTester tester, String message) {
  final Finder sentMessage = find.descendant(
    of: find.byType(UserMessageView),
    matching: find.text(message),
  );

  expect(sentMessage, findsOneWidget);
  expect(readTypedMessage(tester), isEmpty);
}
