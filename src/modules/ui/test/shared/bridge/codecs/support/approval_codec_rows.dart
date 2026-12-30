import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/approval_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/approval_views.dart';

import '../../support/random_run_json.dart';
import 'codec_rows.dart';

const List<EncodableRow> approvalConstructorRows = <EncodableRow>[
  EncodableRow(
    typeName: 'approval_action',
    buildJson: randomApprovalActionJson,
    decode: ApprovalAction.fromJson,
  ),
  EncodableRow(
    typeName: 'push_commits',
    buildJson: randomPushCommitsJson,
    decode: ApprovalAction.fromJson,
  ),
  EncodableRow(
    typeName: 'deploy',
    buildJson: randomDeployJson,
    decode: ApprovalAction.fromJson,
  ),
  EncodableRow(
    typeName: 'delete_branch_or_files',
    buildJson: randomDeleteBranchOrFilesJson,
    decode: ApprovalAction.fromJson,
  ),
  EncodableRow(
    typeName: 'sign_workflow',
    buildJson: randomSignWorkflowJson,
    decode: ApprovalAction.fromJson,
  ),
  EncodableRow(
    typeName: 'run_command',
    buildJson: randomRunCommandJson,
    decode: ApprovalAction.fromJson,
  ),
  EncodableRow(
    typeName: 'improve_skill',
    buildJson: randomImproveSkillJson,
    decode: ApprovalAction.fromJson,
  ),
  EncodableRow(
    typeName: 'approval_request',
    buildJson: randomApprovalRequestJson,
    decode: ApprovalRequest.fromJson,
  ),
  EncodableRow(
    typeName: 'approval_view',
    buildJson: randomApprovalViewJson,
    decode: ApprovalView.fromJson,
  ),
];

const List<EncodableRow> approvalEncodableRows = <EncodableRow>[
  EncodableRow(
    typeName: 'signed_decision',
    buildJson: randomSignedDecisionJson,
    decode: SignedDecision.fromJson,
  ),
  EncodableRow(
    typeName: 'skill_change_view',
    buildJson: randomSkillChangeViewJson,
    decode: SkillChangeView.fromJson,
  ),
  EncodableRow(
    typeName: 'approvals_view',
    buildJson: randomApprovalsViewJson,
    decode: ApprovalsView.fromJson,
  ),
];

Object? randomPushCommitsJson(Random random) {
  return randomJsonOfKind<PushCommits>(
    random: random,
    buildJson: randomApprovalActionJson,
    decode: ApprovalAction.fromJson,
  );
}

Object? randomDeployJson(Random random) {
  return randomJsonOfKind<Deploy>(
    random: random,
    buildJson: randomApprovalActionJson,
    decode: ApprovalAction.fromJson,
  );
}

Object? randomDeleteBranchOrFilesJson(Random random) {
  return randomJsonOfKind<DeleteBranchOrFiles>(
    random: random,
    buildJson: randomApprovalActionJson,
    decode: ApprovalAction.fromJson,
  );
}

Object? randomSignWorkflowJson(Random random) {
  return randomJsonOfKind<SignWorkflow>(
    random: random,
    buildJson: randomApprovalActionJson,
    decode: ApprovalAction.fromJson,
  );
}
