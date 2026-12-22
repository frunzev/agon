import 'dart:async';
import 'dart:math';

import '../../../support/random_inputs.dart';

typedef TwinPairBuilder<Pair> = Future<Pair> Function(Random random);
typedef TwinPairStep<Pair> = Future<void> Function(Random random, Pair pair);
typedef TwinPairCheck<Pair> = FutureOr<void> Function(
  Random random,
  Pair pair,
);

final class TwinSequences<Pair> {
  const TwinSequences({
    required this.sequenceCount,
    required this.longestSequence,
    required this.buildPair,
  });

  final int sequenceCount;
  final int longestSequence;
  final TwinPairBuilder<Pair> buildPair;

  Future<void> run({required int seed, required TwinPairStep<Pair> runStep}) {
    return _runSequences(
      seed: seed,
      fewestSteps: 1,
      runStep: runStep,
      checksAfterSequence: <TwinPairCheck<Pair>>[],
    );
  }

  Future<void> runThenCheck({
    required int seed,
    required TwinPairStep<Pair> runStep,
    required TwinPairCheck<Pair> checkAfterSequence,
  }) {
    return _runSequences(
      seed: seed,
      fewestSteps: 1,
      runStep: runStep,
      checksAfterSequence: <TwinPairCheck<Pair>>[checkAfterSequence],
    );
  }

  Future<void> runPossiblyEmptyThenCheck({
    required int seed,
    required TwinPairStep<Pair> runStep,
    required TwinPairCheck<Pair> checkAfterSequence,
  }) {
    return _runSequences(
      seed: seed,
      fewestSteps: 0,
      runStep: runStep,
      checksAfterSequence: <TwinPairCheck<Pair>>[checkAfterSequence],
    );
  }

  Future<void> _runSequences({
    required int seed,
    required int fewestSteps,
    required TwinPairStep<Pair> runStep,
    required List<TwinPairCheck<Pair>> checksAfterSequence,
  }) async {
    final Random random = seededRandom(seed);

    for (int i = 0; i < sequenceCount; i += 1) {
      final Pair pair = await buildPair(random);
      final int stepCount = fewestSteps + random.nextInt(longestSequence);

      for (int step = 0; step < stepCount; step += 1) {
        await runStep(random, pair);
      }

      for (final TwinPairCheck<Pair> check in checksAfterSequence) {
        await check(random, pair);
      }
    }
  }
}
