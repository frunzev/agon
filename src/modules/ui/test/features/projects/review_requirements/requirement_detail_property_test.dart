import 'dart:math';

import 'package:agent_orchestration/features/projects/review_requirements/requirement_detail.dart';
import 'package:agent_orchestration/features/projects/review_requirements/requirement_scenarios.dart';
import 'package:agent_orchestration/shared/data/models/requirement_review.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/widget_harness.dart';

const int _largestStepCount = 6;
const int _largestWordCount = 30;
const String _shortStep = 'Given a task';
const RequirementKey _key = RequirementKey(
  repositoryAddress: 'github.com/acme/app',
  feature: 'login.feature',
  scenario: 'Scenario: a login',
);
const RequirementRowActions _noActions = RequirementRowActions(
  onReviewChanged: _ignoreReview,
  onAskAgon: _ignoreMessage,
);

Future<void> _ignoreReview(RequirementReviewChoice _) async {}

void _ignoreMessage(String _) {}

List<String> _randomSteps(Random random) {
  final int longStepCount = 1 + random.nextInt(_largestStepCount);
  return <String>[
    _shortStep,
    for (int i = 0; i < longStepCount; i += 1)
      'Then step $i${' says more' * random.nextInt(_largestWordCount)}',
  ];
}

void main() {
  testWidgets('test_requirement_detail_property_every_step_keeps_one_line', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(731001);

    for (int i = 0; i < widgetPropertyIterations * 2; i += 1) {
      final List<String> steps = _randomSteps(random);
      await pumpScrollableAtWidth(
        tester,
        width: randomWidth(random, least: narrowestWidth, most: widestWidth),
        child: RequirementDetail(
          scenario: RequirementScenario(
            path: 'requirements/${_key.feature}',
            name: _key.scenario,
            rule: '',
            steps: steps.join('\n'),
          ),
          choice: RequirementReviewChoice.from(null, key: _key),
          actions: _noActions,
        ),
      );

      expect(tester.takeException(), isNull);
      final double lineHeight = tester.getSize(find.text(_shortStep)).height;
      for (final String step in steps) {
        expect(tester.getSize(find.text(step)).height, lineHeight);
      }
    }
  });
}
