import 'dart:math';

import 'package:agent_orchestration/features/projects/review_requirements/requirement_filters.dart';
import 'package:agent_orchestration/features/projects/review_requirements/requirement_scenarios.dart';
import 'package:agent_orchestration/features/projects/review_requirements/requirement_text.dart';
import 'package:agent_orchestration/shared/data/models/requirement_review.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/random_repository_addresses.dart';
import 'support/random_requirements.dart';
import 'support/random_review_choices.dart';

const int _filterIterations = 200;
const int _largestPadding = 3;
const List<CheckFilter> _namedChecks = <CheckFilter>[
  CheckFilter.checked,
  CheckFilter.notChecked,
];

RequirementFilters _randomFilters(Random random) {
  final RequirementScenario other = randomScenario(random, number: 0);
  return RequirementFilters(
    feature: random.nextBool() ? null : other.feature,
    approval: pickOne(random, ApprovalFilter.values),
    importance: pickOne(random, ImportanceFilter.values),
    check: pickOne(random, CheckFilter.values),
    search: pickOne(random, <String>['', ' ', 'login', 'PUSH', 'case 1']),
  );
}

List<RequirementFilters> _splitFilters(RequirementFilters filters) {
  return <RequirementFilters>[
    RequirementFilters(feature: filters.feature),
    RequirementFilters(approval: filters.approval),
    RequirementFilters(importance: filters.importance),
    RequirementFilters(check: filters.check),
    RequirementFilters(search: filters.search),
  ];
}

String _randomPartOf(Random random, String text) {
  final int start = random.nextInt(text.length);
  final int length = 1 + random.nextInt(text.length - start);
  return text.substring(start, start + length);
}

void _expectSameFilters(RequirementFilters first, RequirementFilters second) {
  expect(first.feature, second.feature);
  expect(first.approval, second.approval);
  expect(first.importance, second.importance);
  expect(first.check, second.check);
  expect(first.search, second.search);
}

void main() {
  test('test_matches_property_needs_every_single_filter_to_match', () {
    final Random random = seededRandom(730501);
    final Set<bool> seenAnswers = <bool>{};

    for (int i = 0; i < _filterIterations; i += 1) {
      final RequirementScenario scenario = randomScenario(
        random,
        number: random.nextInt(3),
      );
      final RequirementReview? review = randomReview(
        random,
        randomRequirementKey(random),
      );
      final AgentFindings findings = randomAgentFindings(random);
      final RequirementFilters filters = _randomFilters(random);
      final bool everyPartMatches = _splitFilters(filters).every(
        (RequirementFilters part) => part.matches(
          scenario: scenario,
          review: review,
          findings: findings,
        ),
      );

      final bool isMatch = filters.matches(
        scenario: scenario,
        review: review,
        findings: findings,
      );

      expect(isMatch, everyPartMatches);
      seenAnswers.add(isMatch);
    }
    expect(seenAnswers, <bool>{true, false});
  });

  test('test_matches_property_feature_filter_keeps_one_feature', () {
    final Random random = seededRandom(730502);

    for (int i = 0; i < propertyIterations; i += 1) {
      final RequirementScenario scenario = randomScenario(random, number: i);
      final String feature = randomScenario(random, number: i).feature;

      final bool isMatch = RequirementFilters(feature: feature).matches(
        scenario: scenario,
        review: null,
        findings: randomAgentFindings(random),
      );

      expect(isMatch, scenario.feature == feature);
    }
  });

  test('test_matches_property_a_check_filter_keeps_rows_with_its_words', () {
    final Random random = seededRandom(730506);

    for (int i = 0; i < propertyIterations; i += 1) {
      final RequirementScenario scenario = randomScenario(random, number: i);
      final AgentFindings findings = randomAgentFindings(random);
      final String rowText = describeChecks(findings.checks);

      for (final CheckFilter check in _namedChecks) {
        final bool isKept = RequirementFilters(check: check)
            .matches(scenario: scenario, review: null, findings: findings);

        expect(
          isKept,
          rowText.startsWith(check.label.toLowerCase()),
          reason: '${check.label}: $rowText',
        );
      }
    }
  });

  test('test_matches_property_an_importance_filter_keeps_only_its_word', () {
    final Random random = seededRandom(730507);

    for (int i = 0; i < propertyIterations; i += 1) {
      final RequirementScenario scenario = randomScenario(random, number: i);
      final RequirementReview? review = randomReview(
        random,
        randomRequirementKey(random),
      );
      final RequirementImportance? importance = review?.importance;

      expect(
        <String>[
          for (final ImportanceFilter filter in ImportanceFilter.values)
            if (RequirementFilters(importance: filter).matches(
              scenario: scenario,
              review: review,
              findings: AgentFindings.none,
            ))
              filter.label,
        ],
        <String>[
          ImportanceFilter.any.label,
          if (importance != null) labelImportance(importance),
        ],
      );
    }
  });

  test('test_matches_property_search_finds_any_part_in_any_case', () {
    final Random random = seededRandom(730503);

    for (int i = 0; i < propertyIterations; i += 1) {
      final RequirementScenario scenario = randomScenario(random, number: i);
      final String text = random.nextBool() || scenario.steps.isEmpty
          ? scenario.name
          : scenario.steps;
      final String padding = ' ' * random.nextInt(_largestPadding);
      final String part = scrambleLetterCase(
        random,
        _randomPartOf(random, text),
      );

      final bool findsPart =
          RequirementFilters(search: '$padding$part$padding').matches(
            scenario: scenario,
            review: null,
            findings: AgentFindings.none,
          );
      final bool findsStranger = RequirementFilters(search: '${part}zebra')
          .matches(
            scenario: scenario,
            review: null,
            findings: AgentFindings.none,
          );

      expect(findsPart, isTrue, reason: part);
      expect(findsStranger, isFalse);
    }
  });

  test('test_with_feature_property_changes_only_the_feature', () {
    final Random random = seededRandom(730504);

    for (int i = 0; i < propertyIterations; i += 1) {
      final RequirementFilters filters = _randomFilters(random);
      final String? feature = _randomFilters(random).feature;

      final RequirementFilters changed = filters.withFeature(feature);

      expect(changed.feature, feature);
      _expectSameFilters(changed.withFeature(filters.feature), filters);
    }
  });

  test('test_copy_with_property_changes_only_the_named_choices', () {
    final Random random = seededRandom(730505);

    for (int i = 0; i < propertyIterations; i += 1) {
      final RequirementFilters filters = _randomFilters(random);
      final RequirementFilters other = _randomFilters(random);

      _expectSameFilters(filters.copyWith(), filters);
      _expectSameFilters(
        filters.copyWith(
          approval: other.approval,
          importance: other.importance,
          check: other.check,
          search: other.search,
        ),
        other.withFeature(filters.feature),
      );
      _expectSameFilters(
        filters
            .copyWith(approval: other.approval)
            .copyWith(approval: filters.approval),
        filters,
      );
    }
  });
}
