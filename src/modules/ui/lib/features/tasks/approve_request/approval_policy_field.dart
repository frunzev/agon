import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/presentation/approval_policy_text.dart';
import 'package:agent_orchestration/shared/widgets/forms/choice_list_field.dart';
import 'package:agent_orchestration/shared/widgets/forms/select_entry.dart';
import 'package:agent_orchestration/shared/widgets/forms/select_field.dart';
import 'package:flutter/material.dart';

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

class ApprovalPolicySelect extends StatelessWidget {
  const ApprovalPolicySelect({
    required this.chosen,
    required this.inheritedLabel,
    required this.inheritedDetail,
    required this.onChanged,
    super.key,
  });

  final ApprovalPolicy? chosen;
  final String inheritedLabel;
  final String inheritedDetail;
  final ValueChanged<ApprovalPolicy?> onChanged;

  @override
  Widget build(BuildContext context) {
    return SelectField<ApprovalPolicy?>(
      value: chosen,
      entries: <SelectEntry<ApprovalPolicy?>>[
        SelectOption<ApprovalPolicy?>(
          value: null,
          label: inheritedLabel,
          detail: inheritedDetail,
        ),
        for (final ApprovalPolicy policy in approvalPolicyChoiceOrder)
          SelectOption<ApprovalPolicy?>(
            value: policy,
            label: describeApprovalPolicyTitle(policy),
            detail: describeApprovalPolicyMenuDetail(policy),
          ),
      ],
      onChanged: onChanged,
    );
  }
}
