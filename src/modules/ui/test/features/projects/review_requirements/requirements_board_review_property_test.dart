import 'dart:async';
import 'dart:math';

import 'package:agent_orchestration/features/projects/review_requirements/requirement_row.dart';
import 'package:agent_orchestration/features/projects/review_requirements/requirement_scenarios.dart';
import 'package:agent_orchestration/shared/data/models/requirement_review.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:agent_orchestration/shared/widgets/app_button_style.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/screens/planned_refusal.dart';
import 'support/requirement_board_steps.dart';
import 'support/requirements_board_rig.dart';

const int _largestChangeCount = 6;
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

Future<void> _changeRandomly(
  WidgetTester tester,
  Random random,
  RequirementScenario scenario,
) {
  if (random.nextBool()) {
    return tapRowButton(tester, scenario, _approveLabel);
  }
  return chooseImportance(
    tester,
    scenario,
    pickOne(random, RequirementImportance.values),
  );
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
          await chooseImportance(tester, scenario, picked);
          importance = picked;
        }

        final RequirementRow row = readRow(tester, scenario);
        expect(row.review?.isApproved ?? false, isApproved);
        expect(row.review?.importance, importance);
        final AppButton button = tester.widget<AppButton>(
          findRowButton(
            scenario,
            isApproved ? _unapproveLabel : _approveLabel,
          ),
        );
        expect(button.tone == ButtonTone.primary, !isApproved);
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
      saveRefusal.problem = refusal.problem;

      await _changeRandomly(tester, random, opened.scenario);
      expect(find.text(refusal.explanation), findsOneWidget);
      expect(readRow(tester, opened.scenario).review, isNull);

      saveRefusal.problem = null;
      await _changeRandomly(tester, random, opened.scenario);
      expect(find.text(refusal.explanation), findsNothing);
      expect(readRow(tester, opened.scenario).review, isNotNull);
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
      await _changeRandomly(tester, random, opened.scenario);

      await closeBoard(tester);
      hold.complete();
      await settleBoard(tester);

      expect(opened.rig.reviews.saveRefusal.attempts, 1);
      expect(tester.takeException(), isNull);
    }
  });
}
