import 'dart:math';

typedef OpenLoadedFixture<Fixture> = Future<Fixture> Function();

typedef RandomFixtureStep<Fixture> = Future<void> Function(
  Random random,
  Fixture fixture,
);

typedef FixtureCheck<Fixture> = void Function(Fixture fixture);

Future<void> runLoadedFixtureSequences<Fixture>(
  Random random, {
  required int sequenceCount,
  required int stepsPerSequence,
  required OpenLoadedFixture<Fixture> openFixture,
  required RandomFixtureStep<Fixture> takeStep,
  required FixtureCheck<Fixture> expectAfterStep,
}) async {
  for (int i = 0; i < sequenceCount; i += 1) {
    final Fixture fixture = await openFixture();

    for (int step = 0; step < stepsPerSequence; step += 1) {
      await takeStep(random, fixture);
      expectAfterStep(fixture);
    }
  }
}
