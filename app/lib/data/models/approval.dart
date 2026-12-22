import 'package:agent_orchestration/data/models/diff_line.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/wire_named.dart';

sealed class ApprovalAction {
  const ApprovalAction();
}

final class PushCommitsAction extends ApprovalAction {
  PushCommitsAction({
    required this.repository,
    required this.branch,
    required List<String> commits,
  }) : commits = List<String>.unmodifiable(commits);

  final String repository;
  final String branch;
  final List<String> commits;
}

final class DeployAction extends ApprovalAction {
  const DeployAction({required this.target});

  final String target;
}

final class DeleteBranchOrFilesAction extends ApprovalAction {
  const DeleteBranchOrFilesAction({
    required this.repository,
    required this.what,
  });

  final String repository;
  final String what;
}

final class SignWorkflowAction extends ApprovalAction {
  const SignWorkflowAction({required this.workflowId});

  final WorkflowId workflowId;
}

final class RunCommandAction extends ApprovalAction {
  const RunCommandAction({
    required this.tool,
    required this.summary,
    required this.command,
  });

  final String tool;
  final String summary;
  final String command;
}

final class SkillChangePreview {
  SkillChangePreview({required this.skillName, required List<DiffLine> lines})
    : lines = List<DiffLine>.unmodifiable(lines);

  final String skillName;
  final List<DiffLine> lines;
}

final class ImproveSkillAction extends ApprovalAction {
  const ImproveSkillAction({required this.summary, required this.preview});

  final String summary;
  final SkillChangePreview? preview;
}

enum ApprovalPolicy implements WireNamed {
  askBeforeRiskyActions('ask_before_risky_actions'),
  neverAsk('never_ask');

  ApprovalPolicy(this.wireName);

  @override
  final String wireName;

  static ApprovalPolicy decode(Object? json) => decodeWireName(values, json);
}

enum ApprovalDecision implements WireNamed {
  approved('approved'),
  denied('denied');

  ApprovalDecision(this.wireName);

  @override
  final String wireName;

  static ApprovalDecision decode(Object? json) => decodeWireName(values, json);
}

final class SignedDecision {
  SignedDecision({required this.decision, required List<int> signature})
    : signature = List<int>.unmodifiable(signature);

  final ApprovalDecision decision;
  final List<int> signature;
}

final class ApprovalRequest {
  const ApprovalRequest({
    required this.id,
    required this.runId,
    required this.action,
    required this.requestedBy,
    required this.requestedAt,
    required this.decision,
  });

  final ApprovalId id;
  final RunId? runId;
  final ApprovalAction action;
  final DeviceId requestedBy;
  final DateTime requestedAt;
  final SignedDecision? decision;

  bool get isPending => decision == null;

  ApprovalRequest withDecision(SignedDecision signedDecision) {
    return ApprovalRequest(
      id: id,
      runId: runId,
      action: action,
      requestedBy: requestedBy,
      requestedAt: requestedAt,
      decision: signedDecision,
    );
  }
}
