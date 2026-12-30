import 'package:agent_orchestration/shared/data/models/approval.dart';

const String approvalPolicyLabel = 'Commands and pushes';
const String workspaceApprovalPolicyNote =
    'Projects, tasks and steps follow this unless they choose their own.';

const List<ApprovalPolicy> approvalPolicyChoiceOrder = <ApprovalPolicy>[
  ApprovalPolicy.neverAsk,
  ApprovalPolicy.askBeforeRiskyActions,
];

String describeApprovalPolicyTitle(ApprovalPolicy policy) {
  return switch (policy) {
    ApprovalPolicy.neverAsk => 'Auto',
    ApprovalPolicy.askBeforeRiskyActions => 'Ask me',
  };
}

String describeApprovalPolicyDetail(ApprovalPolicy policy) {
  return switch (policy) {
    ApprovalPolicy.neverAsk => 'Runs commands and pushes without asking you.',
    ApprovalPolicy.askBeforeRiskyActions =>
      'Asks you before each command and each push.',
  };
}

String describeApprovalPolicyMenuDetail(ApprovalPolicy policy) {
  return switch (policy) {
    ApprovalPolicy.neverAsk => 'Runs commands and pushes without asking',
    ApprovalPolicy.askBeforeRiskyActions =>
      'Asks before each command and push',
  };
}
