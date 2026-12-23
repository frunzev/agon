import 'package:agent_orchestration/data/models/approval.dart';
import 'package:agent_orchestration/presentation/approval_policy_text.dart';
import 'package:agent_orchestration/widgets/forms/choice_list_field.dart';

List<ChoiceOption<ApprovalPolicy>> buildApprovalPolicyChoices() {
  return <ChoiceOption<ApprovalPolicy>>[
    for (final ApprovalPolicy policy in approvalPolicyChoiceOrder)
      ChoiceOption<ApprovalPolicy>(
        value: policy,
        title: describeApprovalPolicyTitle(policy),
        detail: describeApprovalPolicyDetail(policy),
      ),
  ];
}
