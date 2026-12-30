import 'dart:math';

import 'package:agent_orchestration/features/tasks/answer_question/person_step_card.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/person_step.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/parts/run_label_lookup.dart';
import 'package:agent_orchestration/shared/theme/app_colors.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/random_inputs.dart';
import '../approve_request/support/approvals_screen_scene.dart';
import 'support/person_step_card_harness.dart';

const double _gapAboveProblem = 8;

PersonStepCard _buildCardWithChoices(Random random, List<String> choices) {
  final OpenPersonStep asked = randomCardQuestion(random);
  return PersonStepCard(
    openStep: OpenPersonStep(
      runId: asked.runId,
      stepName: asked.stepName,
      question: asked.question,
      choices: choices,
      askedAt: asked.askedAt,
    ),
    incomingResults: const <RunStep>[],
    contextLine: null,
    personStepRepository: HeldPersonStepRepository(),
  );
}

void main() {
  testWidgets('test_person_step_card_property_hint_says_or_after_choices', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(270345);

    for (int count = 0; count < widgetPropertyIterations; count += 1) {
      final List<String> choices = <String>[
        for (int index = 0; index < count; index += 1) 'choice $index',
      ];
      await pumpCard(
        tester,
        width: randomCardWidth(random),
        card: _buildCardWithChoices(random, choices),
      );

      final TextField field = tester.widget(findWrittenAnswerField());
      final String hint = field.decoration!.hintText!;
      expect(hint.startsWith('Or '), choices.isNotEmpty);
    }
  });

  testWidgets('test_person_step_card_property_send_is_as_high_as_the_field', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(270341);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      await pumpCard(
        tester,
        width: randomCardWidth(random),
        card: buildRandomCard(random, HeldPersonStepRepository()),
      );

      expect(
        tester.getSize(findCardButton(sendAnswerLabel)).height,
        tester.getSize(findWrittenAnswerField()).height,
      );
    }
  });

  testWidgets('test_person_step_card_property_problem_stands_at_the_field', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(270342);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      await pumpCard(
        tester,
        width: randomCardWidth(random),
        card: buildRandomCard(random, HeldPersonStepRepository()),
      );
      await tapCardButton(tester, sendAnswerLabel);
      await pumpFrames(tester);

      final double fieldEnd = tester.getRect(findWrittenAnswerField()).bottom;
      final double problemStart = tester
          .getRect(find.text(emptyAnswerProblem))
          .top;
      expect(problemStart - fieldEnd, _gapAboveProblem);
    }
  });

  testWidgets('test_person_step_card_property_the_edge_follows_the_corners', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(270344);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      await pumpCard(
        tester,
        width: randomCardWidth(random),
        card: buildRandomCard(random, HeldPersonStepRepository()),
      );

      final Finder card = find.byType(PersonStepCard);
      final AppColors colors = tester.element(card).colors;
      expect(
        card,
        paints
          ..drrect(color: colors.line)
          ..drrect(color: colors.attention),
      );
    }
  });

  testWidgets('test_person_step_card_property_the_run_name_opens_the_run', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(270343);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AppDependencies dependencies = replaceApprovals(
        buildQuestionDependencies(),
        const <ApprovalRequest>[],
      );
      final ApprovalsScene scene = await pumpApprovalsScreen(
        tester,
        random: random,
        dependencies: dependencies,
      );
      final OpenPersonStep question = dependencies.personStepRepository
          .listOpenPersonSteps()
          .first;
      final String runLabel = findRunLabel(
        runId: question.runId,
        taskRepository: dependencies.taskRepository,
        workflows: dependencies.workflowRepository.listWorkflows(),
      )!;

      await tester.tap(find.text(runLabel).first);
      await pumpFrames(tester);

      final AppRoute opened = scene.navigation.currentRoute;
      expect(opened, isA<TaskRunRoute>());
      expect((opened as TaskRunRoute).runId, question.runId);
    }
  });
}
