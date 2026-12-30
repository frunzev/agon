import 'dart:math';

import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/person_step.dart';

import '../../../../support/random_inputs.dart';

const String _approvalAnswer = 'approved';
const List<String> blankPersonAnswers = <String>[
  '',
  ' ',
  '\t\n',
  '\u00A0',
  '\u3000 ',
];

List<RunId> listStepRunIds(List<OpenPersonStep> openSteps) {
  final List<RunId> runIds = <RunId>[];
  for (final OpenPersonStep openStep in openSteps) {
    if (!runIds.contains(openStep.runId)) {
      runIds.add(openStep.runId);
    }
  }
  return runIds;
}

List<OpenPersonStep> keepStepsOutsideRuns(
  List<OpenPersonStep> openSteps,
  Set<RunId> hiddenRunIds,
) {
  final List<OpenPersonStep> kept = <OpenPersonStep>[];
  for (final OpenPersonStep openStep in openSteps) {
    if (!hiddenRunIds.contains(openStep.runId)) {
      kept.add(openStep);
    }
  }
  return kept;
}

Set<RunId> pickRandomRuns(Random random, List<RunId> runIds) {
  final Set<RunId> picked = <RunId>{};
  for (final RunId runId in runIds) {
    if (random.nextBool()) {
      picked.add(runId);
    }
  }
  return picked;
}

String pickMatchingAnswer(Random random, OpenPersonStep openStep) {
  if (openStep.choices.isEmpty) {
    return '${randomWordPhrase(random)} $_approvalAnswer';
  }
  return pickOne(random, openStep.choices);
}
