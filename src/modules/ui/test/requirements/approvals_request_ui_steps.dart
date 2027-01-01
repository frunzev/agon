import 'package:agent_orchestration/features/tasks/answer_question/person_step_card.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/gallery/gallery_identifiers.dart';
import '../support/gallery/gallery_moments.dart';
import 'approvals_ui_steps.dart';
import 'approvals_ui_world.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';
import 'page_ui_steps.dart';
import 'pages_ui_steps.dart';

const String _taskOfAnotherWorkspace = 'Rename the menu';
final String _longCommitName = 'Fix the login${' ' * 400}and open a door';
const WorkflowId _workflowOfAnotherWorkspace = WorkflowId(
  'workflow-elsewhere',
);

const List<ApprovalsUiStep> approvalsRequestSteps = <ApprovalsUiStep>[
  ApprovalsUiStep(
    pattern: 'an agent of another workspace asks to push to {string}',
    handler: _askFromAnotherWorkspace,
  ),
  ApprovalsUiStep(
    pattern: 'the agent of {string} asks to run {string}',
    handler: _askToRun,
  ),
  ApprovalsUiStep(
    pattern: 'the changed workflow {string} waits for a signature',
    handler: _askToSign,
  ),
  ApprovalsUiStep(
    pattern: 'a changed workflow of another workspace waits for a signature',
    handler: _askToSignElsewhere,
  ),
  ApprovalsUiStep(
    pattern: 'the user presses the entry {string}',
    handler: _pressEntry,
  ),
  ApprovalsUiStep(pattern: 'the page {string} opens', handler: _checkOpenPage),
  ApprovalsUiStep(
    pattern: 'the user writes the answer {string}',
    handler: _writeAnswer,
  ),
  ApprovalsUiStep(
    pattern: 'the agent of {string} asks to push a commit with a long name',
    handler: _askToPushLongName,
  ),
  ApprovalsUiStep(
    pattern: 'the whole name of the commit is in view',
    handler: _checkWholeNameInView,
  ),
  ApprovalsUiStep(pattern: 'the request is denied', handler: _checkDenied),
];

Future<void> _askFromAnotherWorkspace(
  ApprovalsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.raiseRequest(
    buildPushAction(captures.texts.single),
    taskTitle: _taskOfAnotherWorkspace,
  );
}

Future<void> _askToRun(
  ApprovalsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String taskTitle, String command] = captures.texts;
  world.askFor(
    RunCommandAction(tool: 'Bash', summary: 'Run $command', command: command),
    taskTitle: taskTitle,
  );
}

Future<void> _askToSign(
  ApprovalsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final WorkflowId workflowId = findNamedWorkflow(
    world.app.dependencies,
    captures.texts.single,
  ).id;
  _raiseSigningRequest(world, workflowId);
}

Future<void> _askToSignElsewhere(
  ApprovalsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  _raiseSigningRequest(world, _workflowOfAnotherWorkspace);
}

void _raiseSigningRequest(ApprovalsUiWorld world, WorkflowId workflowId) {
  world.tasks.live.approvals.raiseApproval(
    ApprovalRequest(
      id: const ApprovalId('signing-request'),
      runId: null,
      action: SignWorkflowAction(workflowId: workflowId),
      requestedBy: GalleryDeviceIds.airLaptop,
      requestedAt: galleryNow,
      decision: null,
    ),
  );
}

Future<void> _pressEntry(
  ApprovalsUiWorld world,
  StepCaptures captures,
  DataTable table,
) => pressEntry(world.tester, captures.texts.single);

Future<void> _checkOpenPage(
  ApprovalsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(findPage(captures.texts.single), findsOneWidget);
}

Future<void> _writeAnswer(
  ApprovalsUiWorld world,
  StepCaptures captures,
  DataTable table,
) => writeAnswerOnCard(world.tester, captures.texts.single);

Future<void> _checkDenied(
  ApprovalsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.askedApproval.decision?.decision, ApprovalDecision.denied);
}

Future<void> _askToPushLongName(
  ApprovalsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.askFor(
    buildPushAction('main', commit: _longCommitName),
    taskTitle: captures.texts.single,
  );
}

Future<void> _checkWholeNameInView(
  ApprovalsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final Finder name = find.text(_longCommitName);
  final Size view = world.tester.view.physicalSize;
  final double width = view.width / world.tester.view.devicePixelRatio;
  expect(world.tester.getRect(name).right, lessThanOrEqualTo(width));
}

Future<void> writeAnswerOnCard(WidgetTester tester, String answer) async {
  await tester.enterText(find.byType(PersonStepCard), answer);
  await tester.pump();
}
