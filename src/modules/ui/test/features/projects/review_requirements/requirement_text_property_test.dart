import 'dart:math';

import 'package:agent_orchestration/features/projects/review_requirements/requirement_scenarios.dart';
import 'package:agent_orchestration/features/projects/review_requirements/requirement_text.dart';
import 'package:agent_orchestration/shared/data/models/requirement_review.dart';
import 'package:agent_orchestration/shared/widgets/status_label.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import 'support/random_requirements.dart';
import 'support/random_review_choices.dart';

const int _largestCount = 1000;

void main() {
  test('test_describe_tests_property_tells_the_count_in_one_or_many', () {
    final Random random = seededRandom(731001);
    final List<int> counts = <int>[
      0,
      1,
      for (int i = 0; i < propertyIterations; i += 1)
        random.nextInt(_largestCount),
    ];

    for (final int count in counts) {
      final String text = describeTests(count);

      expect(text, startsWith('$count test'));
      expect(text.endsWith('s'), count != 1);
    }
  });

  test('test_describe_checks_property_tells_the_count_only_when_checked', () {
    final Random random = seededRandom(731002);
    final List<int> counts = <int>[
      0,
      1,
      2,
      for (int i = 0; i < propertyIterations; i += 1)
        random.nextInt(_largestCount),
    ];

    for (final int count in counts) {
      final String text = describeChecks(count);

      expect(text.startsWith('not'), count == 0);
      expect(text.contains(' once'), count == 1);
      expect(text.contains(' twice'), count == 2);
      expect(text.contains('$count times'), count > 2);
    }
  });

  test('test_describe_scenario_counts_property_tells_both_counts', () {
    final Random random = seededRandom(731003);

    for (int i = 0; i < propertyIterations; i += 1) {
      final int scenarioCount = random.nextInt(_largestCount);
      final int notApprovedCount = random.nextInt(scenarioCount + 1);
      final String text = describeScenarioCounts(
        scenarioCount: scenarioCount,
        notApprovedCount: notApprovedCount,
      );

      expect(text, startsWith('$scenarioCount scenario'));
      expect(text, endsWith(' · $notApprovedCount not approved'));
      expect(text.contains('scenarios'), scenarioCount != 1);
    }
  });

  test('test_build_approval_label_property_only_approved_reads_approved', () {
    final Random random = seededRandom(731004);

    for (int i = 0; i < propertyIterations; i += 1) {
      final RequirementReview? review = randomReview(
        random,
        randomRequirementKey(random),
      );
      final StatusLabel label = buildApprovalLabel(review);
      final bool isApproved = review?.isApproved ?? false;

      expect(label.text, isApproved ? 'Approved' : 'Not approved');
      expect(label.tone == StatusTone.attention, !isApproved);
    }
  });

  test('test_describe_findings_property_joins_tests_and_checks', () {
    final Random random = seededRandom(731005);

    for (int i = 0; i < propertyIterations; i += 1) {
      final AgentFindings findings = randomAgentFindings(random);
      expect(describeFindings(findings).split(' · '), <String>[
        describeTests(findings.tests),
        describeChecks(findings.checks),
      ]);
    }
  });

  test('test_label_importance_property_labels_differ', () {
    final Set<String> labels = <String>{
      for (final RequirementImportance importance
          in RequirementImportance.values)
        labelImportance(importance),
    };
    expect(labels, hasLength(RequirementImportance.values.length));
  });
}
