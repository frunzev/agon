import 'dart:math';

import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/presentation/approval_policy_text.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/design_folder.dart';
import '../../support/random_inputs.dart';
import 'support/plain_shown_text.dart';

const String _settingsDesignPage = 'settings-commands';
const String _menuDesignPage = 'next/workflow-detail';
const String _commandWord = 'command';
const String _pushWord = 'push';

void main() {
  test('test_describe_approval_policy_title_property_is_a_plain_label_'
      'unique_per_policy', () {
    final Random random = seededRandom(91401);
    final Set<String> titles = <String>{};

    for (int i = 0; i < propertyIterations; i += 1) {
      final ApprovalPolicy policy = pickOne(random, ApprovalPolicy.values);

      final String title = describeApprovalPolicyTitle(policy);

      expectPlainLabel(title);
      expect(describeApprovalPolicyTitle(policy), title);
      titles.add(title);
    }

    expect(titles.length, ApprovalPolicy.values.length);
  });

  test('test_describe_approval_policy_title_property_never_repeats_a_'
      'fallback_title', () {
    final List<String> pickerTitles = <String>[
      for (final ApprovalPolicy policy in ApprovalPolicy.values)
        describeApprovalPolicyTitle(policy),
    ];

    expect(pickerTitles.toSet().length, pickerTitles.length);
  });

  test('test_describe_approval_policy_title_property_matches_the_design', () {
    final String settingsText = readDesignPageText(_settingsDesignPage);

    for (final ApprovalPolicy policy in ApprovalPolicy.values) {
      final String title = describeApprovalPolicyTitle(policy);

      expect(settingsText, contains(title));
    }
  }, skip: readDesignFolderSkipReason());

  test('test_describe_approval_policy_detail_property_is_plain_sentences_'
      'apart_from_the_title', () {
    final Random random = seededRandom(91402);

    for (int i = 0; i < propertyIterations; i += 1) {
      final ApprovalPolicy policy = pickOne(random, ApprovalPolicy.values);

      final String detail = describeApprovalPolicyDetail(policy);

      expectPlainSentences(detail);
      expect(detail, isNot(describeApprovalPolicyTitle(policy)));
      expect(describeApprovalPolicyDetail(policy), detail);
    }
  });

  test('test_describe_approval_policy_detail_property_follows_its_title_in_'
      'the_design', () {
    final String settingsText = readDesignPageText(_settingsDesignPage);

    for (final ApprovalPolicy policy in ApprovalPolicy.values) {
      final String title = describeApprovalPolicyTitle(policy);
      final String detail = describeApprovalPolicyDetail(policy);

      expect(settingsText, contains('$title $detail'));
    }
  }, skip: readDesignFolderSkipReason());

  test('test_describe_approval_policy_menu_detail_property_follows_its_'
      'title_in_the_design', () {
    final String menuText = readDesignPageText(_menuDesignPage);

    for (final ApprovalPolicy policy in ApprovalPolicy.values) {
      final String title = describeApprovalPolicyTitle(policy);
      final String detail = describeApprovalPolicyMenuDetail(policy);

      expectPlainLabel(detail);
      expect(menuText, contains('$title $detail'));
    }
  }, skip: readDesignFolderSkipReason());

  test('test_describe_approval_policy_detail_property_speaks_of_commands_'
      'and_pushes', () {
    for (final ApprovalPolicy policy in ApprovalPolicy.values) {
      final String detail = describeApprovalPolicyDetail(policy);
      final String lowerCaseDetail = detail.toLowerCase();

      expect(lowerCaseDetail, contains(_commandWord));
      expect(lowerCaseDetail, contains(_pushWord));
    }
  });

  test('test_approval_policy_choice_order_property_follows_the_design_'
      'order', () {
    final String settingsText = readDesignPageText(_settingsDesignPage);
    int previousPosition = -1;

    for (final ApprovalPolicy policy in approvalPolicyChoiceOrder) {
      final String title = describeApprovalPolicyTitle(policy);

      final int position = settingsText.indexOf(title, previousPosition + 1);

      expect(position, greaterThan(previousPosition), reason: title);
      previousPosition = position;
    }
  }, skip: readDesignFolderSkipReason());

  test('test_approval_policy_choice_order_property_cannot_be_changed', () {
    final Random random = seededRandom(91403);

    for (int i = 0; i < propertyIterations; i += 1) {
      final ApprovalPolicy policy = pickOne(random, ApprovalPolicy.values);

      expect(
        () => approvalPolicyChoiceOrder.add(policy),
        throwsUnsupportedError,
      );
      expect(approvalPolicyChoiceOrder.length, ApprovalPolicy.values.length);
    }
  });

  test('test_approval_policy_choice_order_property_shows_each_title_once', () {
    final List<String> titles = <String>[
      for (final ApprovalPolicy policy in approvalPolicyChoiceOrder)
        describeApprovalPolicyTitle(policy),
    ];

    expect(titles.toSet().length, titles.length);
    expect(titles.length, ApprovalPolicy.values.length);
  });
}
