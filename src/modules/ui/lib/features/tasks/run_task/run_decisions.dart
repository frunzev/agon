import 'dart:async';

import 'package:agent_orchestration/features/tasks/approve_request/api.dart';
import 'package:agent_orchestration/features/workflows/api.dart';
import 'package:agent_orchestration/shared/chat/decision_card.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/person_step.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/rules/task_groups.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/presentation/device_names.dart';
import 'package:agent_orchestration/shared/presentation/run_text.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:agent_orchestration/shared/widgets/code_block.dart';
import 'package:flutter/widgets.dart';

typedef QuestionAnswering = void Function(
  OpenPersonStep question,
  String answer,
);

const String waitingForApprovalText = 'Waiting for your approval';
const String waitingForAnswerText = 'Waiting for your answer';
const String _runWaitsNote = 'The run waits until you decide.';
const String _chooseOrWriteNote = 'Or write your answer below.';
const String _writeNote = 'Write your answer below.';
const String _laterQuestionNote =
    'To write your own answer, answer the first question first.';

String describeApproveLabel(ApprovalAction action) {
  return switch (action) {
    PushCommitsAction() => 'Approve push',
    RunCommandAction() => 'Approve command',
    _ => approveDecisionLabel,
  };
}

AppIconKind chooseApprovalIcon(ApprovalAction action) {
  return switch (action) {
    RunCommandAction() => AppIconKind.terminal,
    SignWorkflowAction() => AppIconKind.workflow,
    ImproveSkillAction() => AppIconKind.skills,
    PushCommitsAction() ||
    DeployAction() ||
    DeleteBranchOrFilesAction() => AppIconKind.approval,
  };
}

Widget? _buildApprovalContent(BuildContext context, ApprovalAction action) {
  final Color codeFill = context.colors.paper;

  return switch (action) {
    PushCommitsAction() => CodeBlock.wrapped(
      lines: <CodeBlockLine>[
        for (final String commit in action.commits) CodeBlockLine(commit),
      ],
      fill: codeFill,
    ),
    RunCommandAction() => WrappedCodeBlock(
      text: action.command,
      fill: codeFill,
    ),
    ImproveSkillAction(:final SkillChangePreview preview?) =>
      CodeBlock.wrapped(lines: markDiffLines(preview.lines), fill: codeFill),
    _ => null,
  };
}

DecisionCard buildApprovalDecision({
  required BuildContext context,
  required ApprovalRequest request,
  required AppDependencies dependencies,
}) {
  final ApprovalAction action = request.action;
  final ApprovalReview review = ApprovalReview(
    approvalRepository: dependencies.approvalRepository,
    workflowRepository: dependencies.workflowRepository,
    deviceRepository: dependencies.deviceRepository,
    clock: dependencies.clock,
  );
  final DeviceNames deviceNames = DeviceNames(
    dependencies.deviceRepository.listDevices(),
  );
  final String title = describeApprovalTitle(
    action,
    dependencies.workflowRepository.listWorkflows(),
  );
  final BuildContext rootContext = Navigator.of(
    context,
    rootNavigator: true,
  ).context;

  return DecisionCard(
    key: ValueKey<ApprovalId>(request.id),
    icon: chooseApprovalIcon(action),
    title: '$title?',
    announcement: waitingForApprovalText,
    content: _buildApprovalContent(context, action),
    buttons: <Widget>[
      AppButton.primary(
        label: describeApproveLabel(action),
        onPressed: () => unawaited(
          review.decide(
            rootContext: rootContext,
            request: request,
            decision: ApprovalDecision.approved,
          ),
        ),
      ),
      AppButton.secondary(
        label: denyDecisionLabel,
        onPressed: () => unawaited(
          review.decide(
            rootContext: rootContext,
            request: request,
            decision: ApprovalDecision.denied,
          ),
        ),
      ),
    ],
    note: action is PushCommitsAction
        ? '${describeApprovalRepository(action.repository, deviceNames)} · '
              'the agent never gets write access'
        : _runWaitsNote,
  );
}

List<Widget> buildRunDecisions({
  required BuildContext context,
  required Run run,
  required AppDependencies dependencies,
  required QuestionAnswering onAnswered,
}) {
  final List<ApprovalRequest> approvals = listPendingApprovals(
    run,
    dependencies.approvalRepository.listApprovals(),
  );
  final List<OpenPersonStep> questions = listQuestions(
    run,
    dependencies.personStepRepository.listOpenPersonSteps(),
  );
  return <Widget>[
    for (final ApprovalRequest approval in approvals)
      buildApprovalDecision(
        context: context,
        request: approval,
        dependencies: dependencies,
      ),
    for (final OpenPersonStep question in questions)
      buildQuestionDecision(
        question: question,
        note: question == questions.first
            ? _describeWriting(question)
            : _laterQuestionNote,
        onAnswered: (String answer) => onAnswered(question, answer),
      ),
  ];
}

String _describeWriting(OpenPersonStep question) {
  return question.choices.isEmpty ? _writeNote : _chooseOrWriteNote;
}

DecisionCard buildQuestionDecision({
  required OpenPersonStep question,
  required String note,
  required ValueChanged<String> onAnswered,
}) {
  final List<String> choices = question.choices;
  return DecisionCard(
    key: ValueKey<(RunId, String)>((question.runId, question.stepName)),
    icon: AppIconKind.person,
    title: question.question,
    announcement: waitingForAnswerText,
    content: null,
    buttons: <Widget>[
      for (final String choice in choices)
        if (choice == choices.first)
          AppButton.primary(
            label: capitalizeFirstLetter(choice),
            onPressed: () => onAnswered(choice),
          )
        else
          AppButton.secondary(
            label: capitalizeFirstLetter(choice),
            onPressed: () => onAnswered(choice),
          ),
    ],
    note: note,
  );
}
