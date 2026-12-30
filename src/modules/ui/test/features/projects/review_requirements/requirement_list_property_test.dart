import 'dart:math';

import 'package:agent_orchestration/features/projects/review_requirements/requirement_detail.dart';
import 'package:agent_orchestration/features/projects/review_requirements/requirement_filters.dart';
import 'package:agent_orchestration/features/projects/review_requirements/requirement_groups.dart';
import 'package:agent_orchestration/features/projects/review_requirements/requirement_list.dart';
import 'package:agent_orchestration/features/projects/review_requirements/requirement_row.dart';
import 'package:agent_orchestration/features/projects/review_requirements/requirement_scenarios.dart';
import 'package:agent_orchestration/features/projects/review_requirements/requirements_source.dart';
import 'package:agent_orchestration/shared/data/models/requirement_review.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/widget_harness.dart';
import 'support/random_requirements.dart';
import 'support/random_review_choices.dart';
import 'support/requirement_board_steps.dart';

const String _address = 'github.com/acme/app';
const int _largestScenarioCount = 8;
const int _numberSpan = 4;
const int _largestReviewCount = 10;
const double _tolerance = 0.01;
const RequirementRowActions _noActions = RequirementRowActions(
  onReviewChanged: _ignoreReview,
  onAskAgon: _ignoreMessage,
);

Future<void> _ignoreReview(RequirementReviewChoice _) async {}

void _ignoreMessage(String _) {}

LoadedRequirements _randomLoad(Random random) {
  final List<RequirementSample> samples = <RequirementSample>[
    for (int i = 0; i < random.nextInt(_largestScenarioCount); i += 1)
      RequirementSample(
        scenario: randomScenario(random, number: random.nextInt(_numberSpan)),
        tags: const <String>[],
        findings: randomAgentFindings(random),
      ),
  ];
  return LoadedRequirements(
    repositoryAddress: _address,
    features: listFeatures(samples).toList(),
    scenarios: listScenarios(samples),
    findings: indexFindings(samples),
  );
}

LoadedRequirements _randomLoadOfOneRule(Random random) {
  final String feature = 'feature${random.nextInt(_numberSpan)}.feature';
  final int scenarioCount = 2 + random.nextInt(_largestScenarioCount);
  return LoadedRequirements(
    repositoryAddress: _address,
    features: <String>[feature],
    scenarios: <RequirementScenario>[
      for (int number = 0; number < scenarioCount; number += 1)
        RequirementScenario(
          path: 'requirements/$feature',
          name: 'Scenario: case $number',
          rule: 'One rule',
          steps: 'Given case $number',
        ),
    ],
    findings: const <String, Map<String, AgentFindings>>{},
  );
}

Future<void> _pumpList(
  WidgetTester tester,
  Random random, {
  required LoadedRequirements load,
  required List<RequirementReview> reviews,
}) {
  return pumpScrollableAtWidth(
    tester,
    width: randomWidth(random, least: narrowestWidth, most: widestWidth),
    child: RequirementList(
      key: UniqueKey(),
      load: load,
      reviews: indexReviews(reviews),
      filters: const RequirementFilters(),
      openKeys: <RequirementKey>{
        for (final RequirementReview review in reviews) review.key,
      },
      onToggle: (RequirementKey _) {},
      actions: _noActions,
    ),
  );
}

List<RequirementReview> _randomReviews(
  Random random,
  LoadedRequirements load,
) {
  final List<RequirementReview> reviews = <RequirementReview>[];
  for (final RequirementScenario scenario in load.scenarios) {
    final RequirementReview? review = randomReview(
      random,
      keyForScenario(load.repositoryAddress, scenario),
    );
    if (review != null) {
      reviews.add(review);
    }
  }
  return reviews;
}

void main() {
  test('test_index_reviews_property_finds_the_last_review_of_each_key', () {
    final Random random = seededRandom(730901);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<RequirementReview> reviews = <RequirementReview>[
        for (int j = 0; j < random.nextInt(_largestReviewCount); j += 1)
          ?randomReview(random, randomRequirementKey(random)),
      ];

      final Map<RequirementKey, RequirementReview> index = indexReviews(
        reviews,
      );

      expect(index.length, readStandings(reviews).length);
      for (final RequirementReview review in reviews) {
        expect(
          index[review.key],
          same(
            reviews.lastWhere(
              (RequirementReview other) => other.key == review.key,
            ),
          ),
        );
      }
    }
  });

  test('test_key_for_scenario_property_ignores_rule_and_steps', () {
    final Random random = seededRandom(730902);

    for (int i = 0; i < propertyIterations; i += 1) {
      final int number = random.nextInt(_numberSpan);
      final RequirementScenario first = randomScenario(random, number: number);
      final RequirementScenario second = randomScenario(
        random,
        number: number,
      );
      final bool isSameScenario =
          first.feature == second.feature && first.name == second.name;

      expect(
        keyForScenario(_address, first) == keyForScenario(_address, second),
        isSameScenario,
      );
      expect(
        keyForScenario(_address, first) == keyForScenario('other', first),
        isFalse,
      );
    }
  });

  test('test_count_not_approved_property_agrees_with_the_filter', () {
    final Random random = seededRandom(730903);

    for (int i = 0; i < propertyIterations; i += 1) {
      final LoadedRequirements load = _randomLoad(random);
      final ReviewsByRequirement reviews = indexReviews(
        _randomReviews(random, load),
      );
      final List<RequirementGroup> notApproved = groupMatchingRequirements(
        load: load,
        reviews: reviews,
        filters: const RequirementFilters(
          approval: ApprovalFilter.notApproved,
        ),
      );

      expect(
        countNotApproved(load: load, reviews: reviews),
        _listGroupedScenarios(notApproved).length,
      );
    }
  });

  test('test_group_matching_requirements_property_keeps_order_and_rules', () {
    final Random random = seededRandom(730905);

    for (int i = 0; i < propertyIterations; i += 1) {
      final LoadedRequirements load = _randomLoad(random);
      final List<RequirementGroup> groups = groupMatchingRequirements(
        load: load,
        reviews: indexReviews(_randomReviews(random, load)),
        filters: const RequirementFilters(),
      );

      expect(_listGroupedScenarios(groups), load.scenarios);
      for (final RequirementGroup group in groups) {
        expect(group.scenarios, isNotEmpty);
        expect(group.title, isNotEmpty);
        for (final RequirementScenario scenario in group.scenarios) {
          expect(scenario.rule, group.rule);
          expect(scenario.feature, group.feature);
        }
      }
    }
  });

  testWidgets('test_build_property_repeated_scenarios_all_show_in_order', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(730904);

    for (int i = 0; i < widgetPropertyIterations * 2; i += 1) {
      final LoadedRequirements load = _randomLoad(random);
      final List<RequirementReview> reviews = _randomReviews(random, load);
      await _pumpList(tester, random, load: load, reviews: reviews);

      expect(tester.takeException(), isNull);
      final List<RequirementRow> rows = readRows(tester);
      expect(<RequirementScenario>[
        for (final RequirementRow row in rows) row.scenario,
      ], load.scenarios);
      for (final RequirementRow row in rows) {
        expect(row.review == null, !row.isOpen);
        final String rule = row.scenario.rule;
        expect(
          find.textContaining(
            rule.isEmpty ? 'No rule' : rule,
            findRichText: true,
          ),
          findsWidgets,
        );
      }
    }
  });

  testWidgets('test_build_rows_property_a_line_follows_closed_rows_only', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(730906);

    for (int i = 0; i < widgetPropertyIterations * 2; i += 1) {
      final LoadedRequirements load = _randomLoadOfOneRule(random);
      await _pumpList(
        tester,
        random,
        load: load,
        reviews: _randomReviews(random, load),
      );

      final Finder rows = find.byType(RequirementRow);
      for (int j = 1; j < load.scenarios.length; j += 1) {
        final RequirementRow earlier = tester.widget(rows.at(j - 1));
        final double gap =
            tester.getRect(rows.at(j)).top -
            tester.getRect(rows.at(j - 1)).bottom;
        expect(
          gap,
          closeTo(earlier.isOpen ? 0 : AppBorders.thin, _tolerance),
          reason: 'row $j after an open row: ${earlier.isOpen}',
        );
      }
    }
  });
}

List<RequirementScenario> _listGroupedScenarios(
  List<RequirementGroup> groups,
) {
  return <RequirementScenario>[
    for (final RequirementGroup group in groups) ...group.scenarios,
  ];
}
