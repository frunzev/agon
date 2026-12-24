import 'dart:async';

import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/models/approval.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/person_step.dart';
import 'package:agent_orchestration/icons/app_icon_kind.dart';
import 'package:agent_orchestration/presentation/device_names.dart';
import 'package:agent_orchestration/presentation/run_text.dart';
import 'package:agent_orchestration/screens/approvals/approval_dialog.dart';
import 'package:agent_orchestration/screens/approvals/approval_review.dart';
import 'package:agent_orchestration/screens/approvals/approval_text.dart';
import 'package:agent_orchestration/screens/chat/decision_card.dart';
import 'package:agent_orchestration/widgets/app_button.dart';
import 'package:agent_orchestration/widgets/code_block.dart';

const String waitingForApprovalText = 'Waiting for your approval';
const String waitingForAnswerText = 'Waiting for your answer';
const String _runWaitsNote = 'The run waits until you decide.';
const String _chooseOrWriteNote = 'Or write your answer below.';
const String _writeNote = 'Write your answer below.';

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

Widget? _buildApprovalContent(ApprovalAction action) {
  return switch (action) {
    PushCommitsAction() => CodeBlock(
      lines: <CodeBlockLine>[
        for (final String commit in action.commits) CodeBlockLine(commit),
      ],
    ),
    RunCommandAction() => WrappedCodeBlock(text: action.command),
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
    content: _buildApprovalContent(action),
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

DecisionCard buildQuestionDecision({
  required OpenPersonStep question,
  required ValueChanged<String> onAnswered,
}) {
  final List<String> choices = question.choices;
  return DecisionCard(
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
    note: choices.isEmpty ? _writeNote : _chooseOrWriteNote,
  );
}
