import 'package:agent_orchestration/shared/bridge/codecs/approval_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/approval_views.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/workflow_views.dart'
    as node;
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/diff_line.dart';

DiffLine _mapDiffLineFromNode(node.DiffLine line) {
  return DiffLine(change: line.change, text: line.text);
}

SkillChangePreview? _mapSkillChangePreviewFromNode(
  node.SkillChangeView? skillChange,
) {
  if (skillChange == null) {
    return null;
  }

  return SkillChangePreview(
    skillName: skillChange.skillName,
    lines: <DiffLine>[
      for (final node.DiffLine line in skillChange.changes)
        _mapDiffLineFromNode(line),
    ],
  );
}

ApprovalAction mapApprovalActionFromNode(
  node.ApprovalAction action, {
  required node.SkillChangeView? skillChange,
}) {
  return switch (action) {
    node.PushCommits() => PushCommitsAction(
      repository: action.repository,
      branch: action.branch,
      commits: action.commits,
    ),
    node.Deploy() => DeployAction(target: action.target),
    node.DeleteBranchOrFiles() => DeleteBranchOrFilesAction(
      repository: action.repository,
      what: action.what,
    ),
    node.SignWorkflow() => SignWorkflowAction(workflowId: action.workflowId),
    node.RunCommand() => RunCommandAction(
      tool: action.tool,
      summary: action.summary,
      command: action.command,
    ),
    node.ImproveSkill() => ImproveSkillAction(
      summary: action.summary,
      preview: _mapSkillChangePreviewFromNode(skillChange),
    ),
  };
}

SignedDecision mapSignedDecisionFromNode(node.SignedDecision decision) {
  return SignedDecision(
    decision: decision.decision,
    signature: decision.signature,
  );
}

ApprovalRequest mapApprovalViewFromNode(node.ApprovalView view) {
  final node.ApprovalRequest request = view.approval;
  final node.SignedDecision? wireDecision = request.decision;
  final SignedDecision? decision = wireDecision == null
      ? null
      : mapSignedDecisionFromNode(wireDecision);

  return ApprovalRequest(
    id: request.id,
    runId: request.runId,
    action: mapApprovalActionFromNode(
      request.action,
      skillChange: view.skillChange,
    ),
    requestedBy: request.requestedBy,
    requestedAt: request.requestedAt,
    decision: decision,
    isWithdrawn: request.isWithdrawn,
    fingerprint: view.fingerprint,
  );
}
