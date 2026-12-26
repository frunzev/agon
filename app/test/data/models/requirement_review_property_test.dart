import 'dart:math';

import 'package:agent_orchestration/data/models/requirement_review.dart';
import 'package:agent_orchestration/screens/requirements/requirement_filters.dart';
import 'package:agent_orchestration/screens/requirements/requirement_scenarios.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/rules/requirement_review_choices.dart';
import '../../support/random_inputs.dart';

RequirementKey _randomKey(Random random) {
  return RequirementKey(
    repositoryAddress: 'local:/work/shop',
    feature: 'feature${random.nextInt(2)}.feature',
    scenario: 'Scenario: case ${random.nextInt(3)}',
  );
}

RequirementImportance? _randomImportance(Random random) {
  final int choice = random.nextInt(RequirementImportance.values.length + 1);
  if (choice == RequirementImportance.values.length) {
    return null;
  }
  return RequirementImportance.values[choice];
}

RequirementReviewChoice _randomChoice(Random random) {
  return RequirementReviewChoice(
    key: _randomKey(random),
    importance: _randomImportance(random),
    approved: random.nextBool(),
  );
}

void main() {
  test(
    'test_requirement_filters_property_approval_filters_split_the_list',
    () {
      final Random random = seededRandom(23);
      const RequirementScenario scenario = RequirementScenario(
        feature: 'feature0.feature',
        name: 'Scenario: case 0',
        rule: '',
        steps: 'When it runs',
      );
      for (int i = 0; i < propertyIterations; i += 1) {
        final RequirementReviewChoice choice = _randomChoice(random);
        final List<RequirementReview> reviews = applyRequirementReviewChoice(
          reviews: const <RequirementReview>[],
          choice: choice,
        );
        final RequirementReview? review = reviews.isEmpty
            ? null
            : reviews.single;
        final AgentFindings findings = AgentFindings(
          checks: random.nextInt(3),
          tests: random.nextInt(3),
        );

        bool matches(RequirementFilters filters) => filters.matches(
          scenario: scenario,
          review: review,
          findings: findings,
        );

        final bool approvedMatch = matches(
          const RequirementFilters(approval: ApprovalFilter.approved),
        );
        final bool pendingMatch = matches(
          const RequirementFilters(approval: ApprovalFilter.notApproved),
        );
        expect(approvedMatch, isNot(pendingMatch));
        expect(matches(const RequirementFilters()), isTrue);
        final bool checkedMatch = matches(
          const RequirementFilters(check: CheckFilter.checked),
        );
        expect(checkedMatch, findings.checks > 0);
        final int importanceMatches =
            <ImportanceFilter>[
              ImportanceFilter.high,
              ImportanceFilter.medium,
              ImportanceFilter.low,
              ImportanceFilter.notSet,
            ].where((ImportanceFilter importance) {
              return matches(RequirementFilters(importance: importance));
            }).length;
        expect(importanceMatches, 1);
      }
    },
  );
}
