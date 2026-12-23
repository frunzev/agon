import 'dart:math';

import 'package:agent_orchestration/data/models/requirement_review.dart';
import 'package:agent_orchestration/screens/requirements/requirement_filters.dart';
import 'package:agent_orchestration/screens/requirements/requirement_list.dart';
import 'package:agent_orchestration/screens/requirements/requirement_row.dart';
import 'package:agent_orchestration/screens/requirements/requirement_scenarios.dart';
import 'package:agent_orchestration/screens/requirements/requirements_source.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import '../../support/widget_harness.dart';
import 'support/random_requirements.dart';
import 'support/random_review_choices.dart';
import 'support/requirement_board_steps.dart';

const String _address = 'github.com/acme/app';
const int _largestScenarioCount = 8;
const int _numberSpan = 4;
const int _largestReviewCount = 10;
const RequirementRowActions _noActions = RequirementRowActions(
  onReviewChanged: _ignoreReview,
  onAskAgent: _ignoreScenario,
  onDelete: _ignoreScenario,
);

Future<void> _ignoreReview(RequirementReviewChoice _) async {}

Future<void> _ignoreScenario(RequirementScenario _) async {}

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

  test('test_count_requirement_totals_property_agrees_with_the_filters', () {
    final Random random = seededRandom(730903);

    for (int i = 0; i < propertyIterations; i += 1) {
      final LoadedRequirements load = _randomLoad(random);
      final Map<RequirementKey, RequirementReview> reviews = indexReviews(
        _randomReviews(random, load),
      );

      final RequirementTotals totals = countRequirementTotals(
        load: load,
        reviews: reviews,
      );

      expect(totals.scenarios, load.scenarios.length);
      expect(
        totals.approved,
        _countMatches(
          load,
          reviews,
          const RequirementFilters(approval: ApprovalFilter.approved),
        ),
      );
      expect(
        totals.checked,
        _countMatches(
          load,
          reviews,
          const RequirementFilters(check: CheckFilter.checked),
        ),
      );
      expect(
        totals.importanceNotSet,
        _countMatches(
          load,
          reviews,
          const RequirementFilters(importance: ImportanceFilter.notSet),
        ),
      );
      expect(totals.tests, greaterThanOrEqualTo(0));
    }
  });

  testWidgets('test_build_property_repeated_scenarios_all_show_in_order', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(730904);

    for (int i = 0; i < widgetPropertyIterations * 2; i += 1) {
      final LoadedRequirements load = _randomLoad(random);
      final List<RequirementReview> reviews = _randomReviews(random, load);
      await pumpScrollableAtWidth(
        tester,
        width: randomWidth(random, least: narrowestWidth, most: widestWidth),
        child: RequirementList(
          key: ValueKey<int>(i),
          load: load,
          reviews: reviews,
          filters: const RequirementFilters(),
          openKeys: <RequirementKey>{
            for (final RequirementReview review in reviews) review.key,
          },
          onToggle: (RequirementKey _) {},
          actions: _noActions,
        ),
      );

      expect(tester.takeException(), isNull);
      final List<RequirementRow> rows = readRows(tester);
      expect(<RequirementScenario>[
        for (final RequirementRow row in rows) row.scenario,
      ], load.scenarios);
      for (final RequirementRow row in rows) {
        expect(row.review == null, !row.isOpen);
        final String rule = row.scenario.rule;
        expect(
          find.text(
            '${row.scenario.feature}  ›  ${rule.isEmpty ? 'No rule' : rule}',
          ),
          findsWidgets,
        );
      }
      expect(
        find.textContaining('${load.scenarios.length} scenarios · '),
        findsOneWidget,
      );
    }
  });
}

int _countMatches(
  LoadedRequirements load,
  Map<RequirementKey, RequirementReview> reviews,
  RequirementFilters filters,
) {
  int count = 0;
  for (final RequirementScenario scenario in load.scenarios) {
    final bool isMatch = filters.matches(
      scenario: scenario,
      review: reviews[keyForScenario(load.repositoryAddress, scenario)],
      findings: findAgentFindings(load.findings, scenario),
    );
    if (isMatch) {
      count += 1;
    }
  }
  return count;
}
