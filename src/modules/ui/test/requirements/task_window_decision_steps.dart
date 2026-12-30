import 'package:agent_orchestration/features/tasks/approve_request/approval_text.dart';
import 'package:agent_orchestration/shared/chat/decision_card.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import '../support/gallery/gallery_identifiers.dart';
import '../support/gallery/gallery_moments.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';
import 'live_task_world.dart';
import 'task_window_page_steps.dart';
import 'task_window_ui_world.dart';
import 'workflows_ui_dependencies.dart';

const List<String> _askedBranches = <String>['main', 'release'];

Finder _findInCard(Finder wanted) {
  return find.descendant(of: find.byType(DecisionCard), matching: wanted);
}

ApprovalRequest _buildPushApproval(RunId runId, String branch) {
  return ApprovalRequest(
    id: ApprovalId('approval-$branch'),
    runId: runId,
    action: PushCommitsAction(
      repository: 'github.com/acme/app',
      branch: branch,
      commits: const <String>['Fix the login'],
    ),
    requestedBy: GalleryDeviceIds.officeServer,
    requestedAt: galleryNow,
    decision: null,
  );
}

Future<void> _askQuestion(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String title, String question] = captures.texts;
  world.askedQuestion = (title: title, text: question);
}

Future<void> _offerAnswers(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final ({String title, String text}) asked = world.askedQuestion!;
  world.live.questions.ask(
    buildLiveQuestion(
      asked.title,
      question: asked.text,
      choices: captures.texts,
    ),
  );
}

Future<void> _checkQuestionButtons(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(_findInCard(find.text(captures.texts.single)), findsOneWidget);

  final List<String> choices = world.live.questions
      .listOpenPersonSteps()
      .single
      .choices;
  expect(_findInCard(find.byType(AppButton)), findsNWidgets(choices.length));
  for (final String choice in choices) {
    expect(
      _findInCard(find.widgetWithText(AppButton, choice)),
      findsOneWidget,
    );
  }
}

Future<void> _askForTwoApprovals(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  installRunningWorkflow(
    world,
    title: captures.texts.single,
    agents: const <PlacedAgent>[
      (agentName: 'plan', runnerName: 'office-pc'),
      (agentName: 'build-ios', runnerName: 'studio-pc'),
    ],
  );
  final AppDependencies installed = world.workflowDependencies!;
  final Task task = installed.taskRepository.listTasks().single;
  final Run run = installed.taskRepository.listRuns(task.id).single;

  for (final String branch in _askedBranches) {
    world.live.approvals.raiseApproval(_buildPushApproval(run.id, branch));
  }
  world.workflowDependencies = replaceRepositories(
    installed,
    approvalRepository: world.live.approvals,
  );
}

Future<void> _checkBothApprovals(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(find.byType(DecisionCard), findsNWidgets(_askedBranches.length));
  for (final ApprovalRequest approval
      in world.live.approvals.listPendingApprovals()) {
    final PushCommitsAction push = approval.action as PushCommitsAction;
    final String title = '${describePushTitle(push)}?';
    expect(_findInCard(find.text(title)), findsOneWidget);
  }
}

const List<TaskWindowUiStep> taskWindowDecisionSteps = <TaskWindowUiStep>[
  TaskWindowUiStep(
    pattern: 'the agent of {string} asks {string}',
    handler: _askQuestion,
  ),
  TaskWindowUiStep(
    pattern: 'it offers the answers {string} and {string}',
    handler: _offerAnswers,
  ),
  TaskWindowUiStep(
    pattern: 'the chat shows {string} with a button for each answer',
    handler: _checkQuestionButtons,
  ),
  TaskWindowUiStep(
    pattern: 'two agents of {string} each ask for an approval',
    handler: _askForTwoApprovals,
  ),
  TaskWindowUiStep(
    pattern: 'the chat shows both approvals',
    handler: _checkBothApprovals,
  ),
];
