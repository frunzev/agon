import 'dart:async';
import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import '../../../../support/random_inputs.dart';
import 'identifier_ordered_records.dart';
import 'out_of_order_replies.dart';

const int _raceIterations = 10;
const int _longestRace = 12;
const int _longestInOrderRun = 6;

abstract interface class ReplyRace {
  OutOfOrderReplyTransport get transport;

  PendingRaceWork get pendingWork;

  void deliverWaitingAnnouncement();

  Future<void> settle();

  List<String> describeShown();

  List<String> listShownIdentifiers();

  Future<List<String>> describeReload();

  void close();
}

typedef ReplyRaceStep<Race extends ReplyRace> = void Function(
  Random random,
  Race race,
);

typedef ReplyRaceOpening<Race extends ReplyRace> = Future<Race> Function(
  Random random,
);

final class ReplyRaceCase<Race extends ReplyRace> {
  const ReplyRaceCase({
    required this.testedName,
    required this.seed,
    required this.localSteps,
    required this.elsewhereSteps,
  });

  final String testedName;
  final int seed;
  final List<ReplyRaceStep<Race>> localSteps;
  final List<ReplyRaceStep<Race>> elsewhereSteps;
}

void releaseOneHeldReply(Random random, ReplyRace race) {
  race.transport.releaseRandomReply();
}

void deliverOneAnnouncement(Random random, ReplyRace race) {
  race.deliverWaitingAnnouncement();
}

List<ReplyRaceStep<Race>> _listRaceSteps<Race extends ReplyRace>(
  ReplyRaceCase<Race> raceCase,
) {
  return <ReplyRaceStep<Race>>[
    ...raceCase.localSteps,
    ...raceCase.elsewhereSteps,
    releaseOneHeldReply,
    deliverOneAnnouncement,
  ];
}

typedef _MidRaceCheck = void Function(ReplyRace race);

typedef _SettledRaceCheck = FutureOr<void> Function(ReplyRace race);

Future<void> _raceThroughRandomSteps<Race extends ReplyRace>(
  ReplyRaceOpening<Race> openRace,
  List<ReplyRaceStep<Race>> steps, {
  required int seed,
  required _MidRaceCheck checkAfterEachStep,
  required _SettledRaceCheck checkAfterSettling,
}) async {
  final Random random = seededRandom(seed);
  for (int i = 0; i < _raceIterations; i += 1) {
    final Race race = await openRace(random);
    final int stepCount = 1 + random.nextInt(_longestRace);

    for (int step = 0; step < stepCount; step += 1) {
      pickOne(random, steps)(random, race);
      await pumpEventQueue();
      checkAfterEachStep(race);
    }
    await race.settle();

    await checkAfterSettling(race);
    race.close();
  }
}

void _checkNothingMidRace(ReplyRace race) {}

Future<void> _expectShownMatchesAReload(ReplyRace race) async {
  expect(race.describeShown(), await race.describeReload());
}

void _expectShownInIdentifierOrder(ReplyRace race) {
  expect(isInIdentifierOrder(race.listShownIdentifiers()), isTrue);
}

Future<void> _expectRaceEndsLikeAReload<Race extends ReplyRace>(
  ReplyRaceOpening<Race> openRace,
  ReplyRaceCase<Race> raceCase,
) {
  return _raceThroughRandomSteps(
    openRace,
    _listRaceSteps(raceCase),
    seed: raceCase.seed,
    checkAfterEachStep: _checkNothingMidRace,
    checkAfterSettling: _expectShownMatchesAReload,
  );
}

Future<void> _expectInOrderRepliesMatchAReload<Race extends ReplyRace>(
  ReplyRaceOpening<Race> openRace,
  ReplyRaceCase<Race> raceCase,
) async {
  final Random random = seededRandom(raceCase.seed + 1);
  for (int i = 0; i < _raceIterations; i += 1) {
    final Race race = await openRace(random);
    race.transport.isHoldingReplies = false;
    final int stepCount = 1 + random.nextInt(_longestInOrderRun);

    for (int step = 0; step < stepCount; step += 1) {
      pickOne(random, raceCase.localSteps)(random, race);
      await race.pendingWork.finish();

      await _expectShownMatchesAReload(race);
    }
    race.close();
  }
}

Future<void> _expectListingStaysInIdentifierOrder<Race extends ReplyRace>(
  ReplyRaceOpening<Race> openRace,
  ReplyRaceCase<Race> raceCase,
) {
  return _raceThroughRandomSteps(
    openRace,
    _listRaceSteps(raceCase),
    seed: raceCase.seed + 2,
    checkAfterEachStep: _expectShownInIdentifierOrder,
    checkAfterSettling: _expectShownInIdentifierOrder,
  );
}

void registerReplyRaceProperties<Race extends ReplyRace>({
  required ReplyRaceOpening<Race> openRace,
  required ReplyRaceCase<Race> raceCase,
}) {
  final String testedName = raceCase.testedName;
  test('test_${testedName}_property_late_replies_end_like_a_reload', () {
    return _expectRaceEndsLikeAReload(openRace, raceCase);
  });
  test('test_${testedName}_property_in_order_replies_match_a_reload', () {
    return _expectInOrderRepliesMatchAReload(openRace, raceCase);
  });
  test('test_${testedName}_property_listing_stays_in_identifier_order', () {
    return _expectListingStaysInIdentifierOrder(openRace, raceCase);
  });
}
