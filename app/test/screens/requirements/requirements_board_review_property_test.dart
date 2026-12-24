import 'dart:async';
import 'dart:math';

import 'package:agent_orchestration/data/models/requirement_review.dart';
import 'package:agent_orchestration/screens/requirements/requirement_row.dart';
import 'package:agent_orchestration/screens/requirements/requirement_scenarios.dart';
import 'package:agent_orchestration/widgets/app_button.dart';
import 'package:agent_orchestration/widgets/app_button_style.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import '../support/planned_refusal.dart';
import 'support/requirement_board_steps.dart';
import 'support/requirements_board_rig.dart';

const int _largestChangeCount = 6;
const String _askLabel = 'Ask agent';
const String _approveLabel = 'Approve';
const String _unapproveLabel = 'Unapprove';

typedef _OpenedRow = ({
  RequirementsBoardRig rig,
  RequirementScenario scenario,
});

Future<_OpenedRow> _openRowOnBoard(WidgetTester tester, Random random) async {
  final RequirementsBoardRig rig = await openRandomBoard(
    tester,
    random,
    repositoryCount: 1,
  );
  final RequirementScenario scenario = await openRandomRow(tester, random);
  return (rig: rig, scenario: scenario);
}

String _randomReviewLabel(Random random) {
  return pickOne(random, <String>[
    _approveLabel,
    for (final RequirementImportance importance
        in RequirementImportance.values)
      labelImportance(importance),
  ]);
}

void main() {
  testWidgets('test_change_review_property_keeps_every_choice_of_a_person', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(730801);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _OpenedRow opened = await _openRowOnBoard(tester, random);
      final RequirementScenario scenario = opened.scenario;
      bool isApproved = false;
      RequirementImportance? importance;

      final int changeCount = 1 + random.nextInt(_largestChangeCount);
      for (int j = 0; j < changeCount; j += 1) {
        if (random.nextBool()) {
          await tapRowButton(
            tester,
            scenario,
            isApproved ? _unapproveLabel : _approveLabel,
          );
          isApproved = !isApproved;
        } else {
          final RequirementImportance picked = pickOne(
            random,
            RequirementImportance.values,
          );
          await tapRowButton(tester, scenario, labelImportance(picked));
          importance = picked;
        }

        final RequirementRow row = readRow(tester, scenario);
        expect(row.review?.isApproved ?? false, isApproved);
        expect(row.review?.importance, importance);
        for (final RequirementImportance choice
            in RequirementImportance.values) {
          final AppButton button = tester.widget<AppButton>(
            findRowButton(scenario, labelImportance(choice)),
          );
          expect(button.tone == ButtonTone.primary, choice == importance);
        }
      }

      final List<RequirementReview> saved = await opened.rig.reviews
          .listReviews(boardProjectId);
      for (final RequirementReview review in saved) {
        expect(review.key.repositoryAddress, opened.rig.addresses.single);
        expect(review.key.feature, scenario.feature);
        expect(review.key.scenario, scenario.name);
      }
      expect(saved.length, isApproved || importance != null ? 1 : 0);
    }
  });

  testWidgets('test_change_review_property_a_refusal_changes_nothing', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(730802);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _OpenedRow opened = await _openRowOnBoard(tester, random);
      final PlannedRefusal saveRefusal = opened.rig.reviews.saveRefusal;
      final ExplainedRefusal refusal = randomExplainedRefusal(random);
      final String label = _randomReviewLabel(random);
      saveRefusal.problem = refusal.problem;

      await tapRowButton(tester, opened.scenario, label);
      expect(find.text(refusal.explanation), findsOneWidget);
      expect(readRow(tester, opened.scenario).review, isNull);

      saveRefusal.problem = null;
      await tapRowButton(tester, opened.scenario, label);
      expect(find.text(refusal.explanation), findsNothing);
      expect(readRow(tester, opened.scenario).review, isNotNull);
    }
  });

  testWidgets('test_send_to_agent_property_a_refusal_is_told_until_it_works', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(730803);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _OpenedRow opened = await _openRowOnBoard(tester, random);
      final PlannedRefusal sendRefusal = opened.rig.sendRefusal;
      final ExplainedRefusal refusal = randomExplainedRefusal(random);
      sendRefusal.problem = refusal.problem;

      await tapRowButton(tester, opened.scenario, _askLabel);
      expect(find.text(refusal.explanation), findsOneWidget);
      expect(opened.rig.sentMessages, isEmpty);

      sendRefusal.problem = null;
      await tapRowButton(tester, opened.scenario, _askLabel);
      expect(find.text(refusal.explanation), findsNothing);
      expect(opened.rig.sentMessages.length, 1);
    }
  });

  testWidgets('test_dispose_property_late_review_answers_are_quiet', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(730804);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _OpenedRow opened = await _openRowOnBoard(tester, random);
      final Completer<void> hold = Completer<void>();
      opened.rig.reviews.saveHold.hold = hold;
      if (i.isEven) {
        opened.rig.reviews.saveRefusal.problem = randomExplainedRefusal(random)
            .problem;
      }
      await tapRowButton(tester, opened.scenario, _randomReviewLabel(random));

      await closeBoard(tester);
      hold.complete();
      await settleBoard(tester);

      expect(opened.rig.reviews.saveRefusal.attempts, 1);
      expect(tester.takeException(), isNull);
    }
  });
}
