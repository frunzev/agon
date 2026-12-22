import 'dart:math';

import 'package:agent_orchestration/data/gallery/gallery_moments.dart';
import 'package:agent_orchestration/data/models/person_step.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/screens/shared/person_step_card.dart';

import '../../../support/random_inputs.dart';
import 'person_step_question_scenes.dart';

PersonStepCard buildRunPageCard(
  QuestionScene scene,
  OpenPersonStep openStep,
  Run run,
) {
  return scene.questions.buildCardOnRunPage(
    openStep: openStep,
    run: run,
    workflow: findSceneWorkflow(scene, run),
    now: galleryNow,
  ) as PersonStepCard;
}

typedef RunPageCard = ({
  Run run,
  OpenPersonStep openStep,
  PersonStepCard card,
});

List<RunPageCard> buildRandomRunPageCards(Random random, QuestionScene scene) {
  final List<RunPageCard> cards = <RunPageCard>[];
  for (int i = 0; i < propertyIterations; i += 1) {
    final Run run = pickOne(random, listQuestionSceneRuns());
    final OpenPersonStep openStep = randomQuestionOn(random, run);
    final PersonStepCard card = buildRunPageCard(scene, openStep, run);
    cards.add((run: run, openStep: openStep, card: card));
  }
  return cards;
}
