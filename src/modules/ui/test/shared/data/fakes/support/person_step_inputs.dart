import 'dart:math';

import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/person_step.dart';

import '../../../../support/random_branching_workflows.dart';
import '../../../../support/random_inputs.dart';
import '../../../../support/rule_title_white_space_table.dart';

const int _largestRunCount = 3;
const List<String> rustApprovalWords = <String>['approve', 'approved'];

List<String> randomStepChoices(Random random) {
  final List<String> choices = List<String>.of(sampleOutcomes);
  choices.shuffle(random);
  return choices.sublist(0, random.nextInt(choices.length + 1));
}

OpenPersonStep randomOpenStep(Random random, int index) {
  final int runNumber = random.nextInt(_largestRunCount);
  return OpenPersonStep(
    runId: RunId('run-$runNumber'),
    stepName: 'step-$index',
    question: randomWordPhrase(random),
    choices: randomStepChoices(random),
    askedAt: random.nextBool() ? null : randomUtcMoment(random),
  );
}

String padWithRustWhiteSpace(
  Random random,
  RuleTitleWhiteSpaceTable table,
  String text,
) {
  final String before = table.randomWhiteSpaceRun(random);
  final String after = table.randomWhiteSpaceRun(random);
  return '$before$text$after';
}

String? matchChoiceLikeRust({
  required RuleTitleWhiteSpaceTable table,
  required String answer,
  required List<String> choices,
}) {
  final String normalizedAnswer = table.trimByModel(answer).toLowerCase();
  for (final String choice in choices) {
    if (choice.toLowerCase() == normalizedAnswer) {
      return choice;
    }
  }
  if (!rustApprovalWords.contains(normalizedAnswer)) {
    return null;
  }
  for (final String choice in choices) {
    if (rustApprovalWords.contains(choice)) {
      return choice;
    }
  }
  return null;
}

bool isAcceptedLikeRust({
  required RuleTitleWhiteSpaceTable table,
  required String answer,
  required List<String> choices,
}) {
  if (table.trimByModel(answer).isEmpty) {
    return false;
  }
  if (choices.isEmpty) {
    return true;
  }
  final String? match = matchChoiceLikeRust(
    table: table,
    answer: answer,
    choices: choices,
  );
  return match != null;
}
