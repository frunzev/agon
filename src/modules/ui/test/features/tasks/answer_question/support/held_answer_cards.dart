import 'dart:async';
import 'dart:math';

import 'package:agent_orchestration/features/tasks/answer_question/person_step_card.dart';
import 'package:flutter_test/flutter_test.dart';

import 'person_step_card_harness.dart';

typedef HeldAnswerCard = ({
  HeldPersonStepRepository repository,
  Completer<void> slowNode,
  PersonStepCard card,
});

Future<HeldAnswerCard> pumpRandomCardWithHeldAnswer(
  WidgetTester tester,
  Random random,
) async {
  final HeldPersonStepRepository repository = HeldPersonStepRepository();
  final Completer<void> slowNode = Completer<void>();
  repository.heldAnswer = slowNode;
  final PersonStepCard card = buildRandomCard(random, repository);
  await pumpCard(tester, width: randomCardWidth(random), card: card);
  return (repository: repository, slowNode: slowNode, card: card);
}
