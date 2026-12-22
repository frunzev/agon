import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/run.dart';

import '../../../support/random_inputs.dart';

typedef RunChange = ({Run before, Run after});
typedef StepPair = ({RunStep before, RunStep after});
typedef RandomRunChangeMaker = RunChange Function(Random random);

List<RunChange> collectRandomRunChanges(
  int seed,
  RandomRunChangeMaker makeRandomChange,
) {
  final Random random = seededRandom(seed);
  final List<RunChange> changes = <RunChange>[];
  for (int i = 0; i < propertyIterations; i += 1) {
    changes.add(makeRandomChange(random));
  }
  return changes;
}

List<StepPair> pairStepsByPosition(RunChange change) {
  final List<StepPair> pairs = <StepPair>[];
  for (int index = 0; index < change.before.steps.length; index += 1) {
    final RunStep before = change.before.steps[index];
    final RunStep after = change.after.steps[index];
    pairs.add((before: before, after: after));
  }
  return pairs;
}

List<StepPair> collectRandomStepPairs(
  int seed,
  RandomRunChangeMaker makeRandomChange,
) {
  final List<StepPair> pairs = <StepPair>[];
  final List<RunChange> changes = collectRandomRunChanges(
    seed,
    makeRandomChange,
  );
  for (final RunChange change in changes) {
    pairs.addAll(pairStepsByPosition(change));
  }
  return pairs;
}

void expectStepKeptItsFindings(StepPair pair) {
  expect(pair.after.result, pair.before.result);
  expect(pair.after.outcome, pair.before.outcome);
  expect(pair.after.loopSource, pair.before.loopSource);
  expect(pair.after.earlierRounds, pair.before.earlierRounds);
}
