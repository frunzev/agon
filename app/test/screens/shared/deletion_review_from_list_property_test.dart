import 'dart:math';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/screens/shared/delete_confirmation_dialog.dart';
import 'package:agent_orchestration/screens/shared/deletion_prompts.dart';
import 'package:agent_orchestration/screens/shared/deletion_refusal_dialog.dart';
import 'package:agent_orchestration/screens/shared/deletion_review.dart';
import 'package:agent_orchestration/widgets/app_button.dart';

import '../../support/app_harness.dart';
import '../../support/random_inputs.dart';
import '../../support/widget_harness.dart';
import 'support/deletion_review_harness.dart';

final class _ListDeletionRig {
  _ListDeletionRig({required this.prompt, required this.problem});

  final DeletionPrompt prompt;
  final Object? problem;
  final List<Future<Object?>> reviewOutcomes = <Future<Object?>>[];
  int deleteAttempts = 0;

  Future<void> deleteRecord() {
    deleteAttempts += 1;
    final Object? plannedProblem = problem;
    if (plannedProblem == null) {
      return Future<void>.value();
    }
    return Future<void>.error(plannedProblem);
  }

  void startReview(BuildContext listContext) {
    final Future<void> review = reviewDeletionFromList(
      context: listContext,
      prompt: prompt,
      deleteRecord: deleteRecord,
    );
    reviewOutcomes.add(catchReviewProblem(review));
  }
}

class _ListPage extends StatelessWidget {
  const _ListPage({required this.rig});

  final _ListDeletionRig rig;

  @override
  Widget build(BuildContext context) {
    return Center(
      child: AppButton.secondary(
        label: openDeletionLabel,
        onPressed: () => rig.startReview(context),
      ),
    );
  }
}

Future<_ListDeletionRig> _openListDeletion(
  WidgetTester tester,
  Random random, {
  required Object? problem,
}) async {
  final _ListDeletionRig rig = _ListDeletionRig(
    prompt: randomDeletionPrompt(random),
    problem: problem,
  );
  final double width = randomWidth(
    random,
    least: narrowestWidth,
    most: widestWidth,
  );
  useViewSize(tester, Size(width, desktopHeight));
  await tester.pumpWidget(const SizedBox.shrink());
  await tester.pumpWidget(
    wrapInApp(_ListPage(rig: rig), platform: platformMeantByWidth(width)),
  );
  await tester.pump();
  await tapAppButton(tester, openDeletionLabel);
  return rig;
}

Future<void> _dismissDialog(WidgetTester tester) async {
  await tester.tapAt(const Offset(1, 1));
  await pumpFrames(tester);
}

void main() {
  testWidgets('test_review_deletion_from_list_property_asks_before_deleting', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(95101);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _ListDeletionRig rig = await _openListDeletion(
        tester,
        random,
        problem: null,
      );

      expect(find.byType(DeleteConfirmationDialog), findsOneWidget);
      expect(rig.deleteAttempts, 0);
      await tapAppButton(tester, rig.prompt.keepLabel);
    }
  });

  testWidgets(
    'test_review_deletion_from_list_property_confirming_deletes_exactly_'
    'once_and_stays_on_the_list',
    (WidgetTester tester) async {
      final Random random = seededRandom(95102);

      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final _ListDeletionRig rig = await _openListDeletion(
          tester,
          random,
          problem: null,
        );

        await tapAppButton(tester, rig.prompt.deleteLabel);

        expect(rig.deleteAttempts, 1);
        expect(await rig.reviewOutcomes.single, isNull);
        expect(find.byType(DeleteConfirmationDialog), findsNothing);
        expect(find.text(openDeletionLabel), findsOneWidget);
      }
    },
  );

  testWidgets(
    'test_review_deletion_from_list_property_refusal_explains_and_offers_'
    'only_keeping',
    (WidgetTester tester) async {
      final Random random = seededRandom(95103);

      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final String reason = 'Refused ${randomText(random)}';
        final _ListDeletionRig rig = await _openListDeletion(
          tester,
          random,
          problem: PeopleFacingRefusal(reason),
        );

        await tapAppButton(tester, rig.prompt.deleteLabel);

        expect(rig.deleteAttempts, 1);
        expect(find.byType(DeletionRefusalDialog), findsOneWidget);
        expect(find.text(reason), findsOneWidget);
        expect(
          find.widgetWithText(AppButton, rig.prompt.deleteLabel),
          findsNothing,
        );
        await tapAppButton(tester, rig.prompt.keepLabel);
        expect(find.byType(DeletionRefusalDialog), findsNothing);
        expect(await rig.reviewOutcomes.single, isNull);
      }
    },
  );

  testWidgets(
    'test_review_deletion_from_list_property_unexplained_problem_is_not_'
    'hidden',
    (WidgetTester tester) async {
      final Random random = seededRandom(95104);

      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final FormatException problem = FormatException(randomText(random));
        final _ListDeletionRig rig = await _openListDeletion(
          tester,
          random,
          problem: problem,
        );

        await tapAppButton(tester, rig.prompt.deleteLabel);

        expect(await rig.reviewOutcomes.single, same(problem));
        expect(find.byType(DeletionRefusalDialog), findsNothing);
      }
    },
  );

  testWidgets('test_confirm_deletion_property_shows_the_prompts_words', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(95105);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _ListDeletionRig rig = await _openListDeletion(
        tester,
        random,
        problem: null,
      );

      expect(find.text(rig.prompt.title), findsOneWidget);
      expect(find.text(rig.prompt.explanation), findsOneWidget);
      expect(find.widgetWithText(AppButton, rig.prompt.keepLabel), findsOne);
      expect(find.widgetWithText(AppButton, rig.prompt.deleteLabel), findsOne);
      await tapAppButton(tester, rig.prompt.keepLabel);
    }
  });

  testWidgets('test_confirm_deletion_property_dismissing_counts_as_keeping', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(95106);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _ListDeletionRig rig = await _openListDeletion(
        tester,
        random,
        problem: null,
      );

      await _dismissDialog(tester);

      expect(find.byType(DeleteConfirmationDialog), findsNothing);
      expect(rig.deleteAttempts, 0);
      expect(await rig.reviewOutcomes.single, isNull);
    }
  });

  testWidgets('test_confirm_deletion_property_only_the_delete_button_'
      'confirms', (WidgetTester tester) async {
    final Random random = seededRandom(95107);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _ListDeletionRig rig = await _openListDeletion(
        tester,
        random,
        problem: null,
      );
      final bool confirms = random.nextBool();

      await tapAppButton(
        tester,
        confirms ? rig.prompt.deleteLabel : rig.prompt.keepLabel,
      );

      expect(rig.deleteAttempts, confirms ? 1 : 0);
      expect(await rig.reviewOutcomes.single, isNull);
    }
  });
}
