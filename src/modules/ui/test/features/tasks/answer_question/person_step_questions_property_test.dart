import 'dart:math';

import 'package:agent_orchestration/features/tasks/answer_question/person_step_card.dart';
import 'package:agent_orchestration/features/tasks/answer_question/person_step_questions.dart';
import 'package:agent_orchestration/shared/data/models/person_step.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/presentation/time_phrases.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../shared/parts/support/person_step_question_scenes.dart';
import '../../../support/fakes.dart';
import '../../../support/gallery/gallery_moments.dart';
import '../../../support/random_inputs.dart';

const String _askedPrefix = 'Asked ';
const String _waitingText = 'Waiting for your answer';
const int _largestMinutesInAnHour = 59;

PersonStepCard _buildCard(QuestionScene scene, OpenPersonStep openStep) {
  return scene.questions.buildCardInApprovals(
    openStep: openStep,
    now: galleryNow,
  ) as PersonStepCard;
}

void main() {
  test('test_describe_asked_time_property_no_moment_waits_for_answer', () {
    final Random random = seededRandom(111101);

    for (int i = 0; i < propertyIterations; i += 1) {
      final DateTime now = randomLocalMoment(random);

      expect(describeAskedTime(null, now), _waitingText);
    }
  });

  test('test_describe_asked_time_property_reads_asked_then_lowercase', () {
    final Random random = seededRandom(111102);

    for (int i = 0; i < propertyIterations; i += 1) {
      final DateTime now = randomLocalMoment(random);
      final DateTime askedAt = randomLocalMoment(random);

      final String shown = describeAskedTime(askedAt, now);
      final String phrase = shown.substring(_askedPrefix.length);
      final String timeSince = describeTimeSince(askedAt, now);

      expect(shown, startsWith(_askedPrefix));
      expect(phrase[0], phrase[0].toLowerCase(), reason: shown);
      expect(phrase.toLowerCase(), timeSince.toLowerCase());
      expect(phrase.substring(1), timeSince.substring(1));
    }
  });

  test('test_describe_asked_time_property_recent_reads_minutes_ago', () {
    final Random random = seededRandom(111103);

    for (int i = 0; i < propertyIterations; i += 1) {
      final DateTime now = randomLocalMoment(random);
      final int minutes = 1 + random.nextInt(_largestMinutesInAnHour);
      final DateTime askedAt = now.subtract(Duration(minutes: minutes));

      expect(describeAskedTime(askedAt, now), 'Asked $minutes min ago');
    }
  });

  test('test_person_step_questions_property_keeps_every_repository', () {
    for (int i = 0; i < 20; i += 1) {
      final QuestionScene scene = buildGalleryQuestionScene();

      expect(scene.questions.taskRepository, same(scene.taskRepository));
      expect(
        scene.questions.workflowRepository,
        same(scene.workflowRepository),
      );
      expect(
        scene.questions.personStepRepository,
        same(scene.personStepRepository),
      );
    }
  });

  test('test_person_step_questions_property_cards_answer_through_it', () {
    final Random random = seededRandom(111108);

    for (int i = 0; i < 40; i += 1) {
      final QuestionScene scene = buildGalleryQuestionScene();
      final Run run = pickOne(random, listQuestionSceneRuns());
      final OpenPersonStep openStep = randomQuestionOn(random, run);

      final PersonStepCard approvalsCard =
          scene.questions.buildCardInApprovals(
            openStep: openStep,
            now: galleryNow,
          ) as PersonStepCard;

      expect(
        approvalsCard.personStepRepository,
        same(scene.personStepRepository),
      );
    }
  });

  test('test_person_step_questions_property_builders_stay_apart', () {
    final Random random = seededRandom(111109);

    for (int i = 0; i < 40; i += 1) {
      final QuestionScene first = buildGalleryQuestionScene();
      final QuestionScene second = buildGalleryQuestionScene();
      final Run run = pickOne(random, listQuestionSceneRuns());
      final OpenPersonStep openStep = randomQuestionOn(random, run);

      final PersonStepCard firstCard = _buildCard(first, openStep);
      final PersonStepCard secondCard = _buildCard(second, openStep);

      final FakePersonStepRepository firstRepository =
          firstCard.personStepRepository as FakePersonStepRepository;
      expect(firstRepository, same(first.personStepRepository));
      expect(secondCard.personStepRepository, isNot(same(firstRepository)));
    }
  });
}
