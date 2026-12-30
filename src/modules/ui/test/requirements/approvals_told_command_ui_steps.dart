import 'package:agent_orchestration/shared/data/models/approval.dart';

import '../support/command_stories.dart';
import 'approvals_ui_steps.dart';
import 'approvals_ui_world.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';

const List<ApprovalsUiStep> approvalsToldCommandSteps = <ApprovalsUiStep>[
  ApprovalsUiStep(
    pattern: 'the user allowed the agent of {string} to run {string}',
    handler: _allowCommand,
  ),
  ApprovalsUiStep(
    pattern: 'the user denied the agent of {string} to run {string}',
    handler: _denyCommand,
  ),
];

Future<void> _allowCommand(
  ApprovalsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async => _decideCommand(world, captures, ApprovalDecision.approved);

Future<void> _denyCommand(
  ApprovalsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async => _decideCommand(world, captures, ApprovalDecision.denied);

void _decideCommand(
  ApprovalsUiWorld world,
  StepCaptures captures,
  ApprovalDecision decision,
) {
  final [String taskTitle, String command] = captures.texts;
  final ToldRun told = tellDecidedCommand(
    taskTitle: taskTitle,
    command: command,
    decision: decision,
  );
  addToldRun(world, told);
}

void addToldRun(ApprovalsUiWorld world, ToldRun told) {
  world.tasks.tasks.add(told.task);
  world.tasks.runs.add(told.run);
  told.approvals.forEach(world.tasks.live.approvals.raiseApproval);
}
