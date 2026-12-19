import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/requirement_review.dart';
import 'package:agent_orchestration/screens/requirements/requirement_filters.dart';
import 'package:agent_orchestration/screens/requirements/requirement_scenarios.dart';

import '../../support/random_inputs.dart';

const DeviceId _firstDevice = DeviceId('first-device');
const DeviceId _secondDevice = DeviceId('second-device');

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

bool _isEmpty(RequirementReviewChoice choice) {
  return choice.importance == null && !choice.approved;
}

void main() {
  test('test_apply_requirement_review_choice_property_last_choice_wins', () {
    final Random random = seededRandom(21);
    for (int i = 0; i < propertyIterations; i += 1) {
      final List<RequirementReviewChoice> choices = <RequirementReviewChoice>[
        for (int c = 0; c < 1 + random.nextInt(10); c += 1)
          _randomChoice(random),
      ];
      List<RequirementReview> reviews = const <RequirementReview>[];
      for (int c = 0; c < choices.length; c += 1) {
        reviews = applyRequirementReviewChoice(
          reviews: reviews,
          choice: choices[c],
          approver: _firstDevice,
          now: DateTime.utc(2026, 1, 1, 0, 0, c),
        );
      }

      final Map<RequirementKey, RequirementReviewChoice> lastChoices =
          <RequirementKey, RequirementReviewChoice>{
            for (final RequirementReviewChoice choice in choices)
              choice.key: choice,
          };
      for (final RequirementReviewChoice choice in lastChoices.values) {
        final List<RequirementReview> found = reviews
            .where((RequirementReview review) => review.key == choice.key)
            .toList();
        if (_isEmpty(choice)) {
          expect(found, isEmpty);
          continue;
        }
        expect(found.length, 1);
        expect(found.single.importance, choice.importance);
        expect(found.single.approval != null, choice.approved);
      }
    }
  });

  test(
    'test_apply_requirement_review_choice_property_keeps_first_approval',
    () {
      final Random random = seededRandom(22);
      for (int i = 0; i < propertyIterations; i += 1) {
        final RequirementReviewChoice approved = _randomChoice(random)
            .withApproval(approved: true);
        final DateTime firstMoment = DateTime.utc(2026);

        final List<RequirementReview> afterFirst =
            applyRequirementReviewChoice(
              reviews: const <RequirementReview>[],
              choice: approved,
              approver: _firstDevice,
              now: firstMoment,
            );
        final List<RequirementReview> afterSecond =
            applyRequirementReviewChoice(
              reviews: afterFirst,
              choice: approved.withImportance(RequirementImportance.low),
              approver: _secondDevice,
              now: DateTime.utc(2026, 2),
            );

        final RequirementApproval approval = afterSecond.single.approval!;
        expect(approval.approvedBy, _firstDevice);
        expect(approval.approvedAt, firstMoment);
      }
    },
  );

  test(
    'test_requirement_filters_property_approval_filters_split_the_list',
    () {
      final Random random = seededRandom(23);
      const RequirementScenario scenario = RequirementScenario(
        feature: 'feature0.feature',
        name: 'Scenario: case 0',
        rule: '',
        tags: <String>[],
        steps: 'When it runs',
      );
      for (int i = 0; i < propertyIterations; i += 1) {
        final RequirementReviewChoice choice = _randomChoice(random);
        final List<RequirementReview> reviews = applyRequirementReviewChoice(
          reviews: const <RequirementReview>[],
          choice: choice,
          approver: _firstDevice,
          now: DateTime.utc(2026),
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
