import 'package:agent_orchestration/data/models/approval.dart';
import 'package:agent_orchestration/presentation/approval_policy_text.dart';
import 'package:agent_orchestration/screens/shared/approval_policy_field.dart';
import 'package:agent_orchestration/widgets/forms/choice_list_field.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  test('test_build_approval_policy_choices_property_follows_choice_order', () {
    final List<ChoiceOption<ApprovalPolicy>> choices =
        buildApprovalPolicyChoices();

    expect(<ApprovalPolicy>[
      for (final ChoiceOption<ApprovalPolicy> choice in choices) choice.value,
    ], approvalPolicyChoiceOrder);
    for (final ChoiceOption<ApprovalPolicy> choice in choices) {
      expect(choice.title, describeApprovalPolicyTitle(choice.value));
      expect(choice.detail, describeApprovalPolicyDetail(choice.value));
    }
  });
}
