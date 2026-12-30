import 'package:agent_orchestration/features/tasks/approve_request/approval_policy_field.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/presentation/approval_policy_text.dart';
import 'package:agent_orchestration/shared/widgets/forms/choice_list_field.dart';
import 'package:flutter_test/flutter_test.dart';

List<Object?> _describeChoice<T>(ChoiceOption<T> choice) {
  return <Object?>[choice.value, choice.title, choice.detail];
}

void main() {
  test('test_build_approval_policy_choices_property_every_policy_once', () {
    final List<ApprovalPolicy> values = <ApprovalPolicy>[
      for (final ChoiceOption<ApprovalPolicy> choice
          in buildApprovalPolicyChoices())
        choice.value,
    ];

    expect(values.toSet(), ApprovalPolicy.values.toSet());
    expect(values, hasLength(ApprovalPolicy.values.length));
  });

  test('test_build_approval_policy_choices_property_texts_match_the_'
      'policy', () {
    for (final ChoiceOption<ApprovalPolicy> choice
        in buildApprovalPolicyChoices()) {
      expect(choice.title, describeApprovalPolicyTitle(choice.value));
      expect(choice.detail, describeApprovalPolicyDetail(choice.value));
    }
  });

  test('test_build_approval_policy_choices_property_titles_are_distinct_'
      'and_stable', () {
    final List<ChoiceOption<ApprovalPolicy>> first =
        buildApprovalPolicyChoices();
    final List<ChoiceOption<ApprovalPolicy>> second =
        buildApprovalPolicyChoices();
    final Set<String> titles = <String>{
      for (final ChoiceOption<ApprovalPolicy> choice in first) choice.title,
    };

    expect(titles, hasLength(first.length));
    expect(
      second.map(_describeChoice<ApprovalPolicy>).toList(),
      first.map(_describeChoice<ApprovalPolicy>).toList(),
    );
  });
}
