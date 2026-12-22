import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/data/repository/record_not_found.dart';

import '../../support/random_inputs.dart';
import 'support/runner_inputs.dart';
import 'support/seeded_runner_repositories.dart';

const String _typePrefix = 'test_fake_runner_repository';
const int _longestSequence = 12;

Future<void> _checkOnlyTheChangedRunnerDiffers(
  Random random,
  SeededRunners seeded,
) async {
  final Runner changed = pickOne(random, seeded.runners);

  final Runner stored = await pauseOrResumeRunner(
    random,
    seeded.repository,
    changed.deviceId,
  );

  final Runner expectedChanged = stored.acceptingNewRuns
      ? changed.asAcceptingNewRuns()
      : changed.asPaused();
  final List<String> expected = <String>[];
  for (final Runner runner in seeded.runners) {
    final bool isChanged = runner.deviceId == changed.deviceId;
    final Runner shown = isChanged ? expectedChanged : runner;
    expected.add(describeRunner(shown));
  }
  expect(describeRunners(seeded.repository.listRunners()), expected);
}

Future<void> _checkFoundRunnersShowTheLatestChange(
  Random random,
  SeededRunners seeded,
) async {
  final Map<DeviceId, bool> expectedAccepting = <DeviceId, bool>{
    for (final Runner runner in seeded.runners)
      runner.deviceId: runner.acceptingNewRuns,
  };

  final int stepCount = 1 + random.nextInt(_longestSequence);
  for (int step = 0; step < stepCount; step += 1) {
    final DeviceId deviceId = pickOne(random, seeded.runners).deviceId;
    final Runner stored = await pauseOrResumeRunner(
      random,
      seeded.repository,
      deviceId,
    );
    expectedAccepting[deviceId] = stored.acceptingNewRuns;
  }

  for (final Runner runner in seeded.runners) {
    final Runner found = seeded.repository.findRunner(runner.deviceId);
    expect(found.acceptingNewRuns, expectedAccepting[runner.deviceId]);
  }
}

void main() {
  test('${_typePrefix}_new_property_keeps_every_seeded_record', () {
    final Random random = seededRandom(66101);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<Runner> runners = randomDistinctRunners(random);
      final List<PlaceOffer> offers = randomPlaceOffers(random);
      final String? problem = randomOfferProblem(random);

      final FakeRunnerRepository repository = buildRunnerRepository(
        runners: runners,
        offers: offers,
        problem: problem,
      );

      expect(
        describeRunners(repository.listRunners()),
        describeRunners(runners),
      );
      expect(repository.findThisDeviceOffers(), orderedEquals(offers));
      expect(repository.findThisRunnerProblem(), problem);
    }
  });

  test('${_typePrefix}_new_property_later_seed_edits_do_not_leak', () {
    final Random random = seededRandom(66102);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<Runner> runners = randomDistinctRunners(random);
      final List<PlaceOffer> offers = randomPlaceOffers(random);
      final List<String> runnersBefore = describeRunners(runners);
      final List<PlaceOffer> offersBefore = List<PlaceOffer>.of(offers);
      final FakeRunnerRepository repository = buildRunnerRepository(
        runners: runners,
        offers: offers,
        problem: null,
      );

      runners.clear();
      offers.add(
        const PlaceOffer(place: AgentPlace.container, problem: 'late'),
      );

      expect(describeRunners(repository.listRunners()), runnersBefore);
      expect(repository.findThisDeviceOffers(), orderedEquals(offersBefore));
    }
  });

  test('${_typePrefix}_new_property_shown_lists_cannot_be_edited', () {
    final Random random = seededRandom(66103);

    for (int i = 0; i < propertyIterations; i += 1) {
      final FakeRunnerRepository repository = buildRunnerRepository(
        runners: randomDistinctRunners(random),
        offers: randomPlaceOffers(random),
        problem: null,
      );
      final PlaceOffer extra = PlaceOffer(
        place: pickOne(random, AgentPlace.values),
        problem: null,
      );

      expect(repository.listRunners().clear, throwsUnsupportedError);
      expect(
        () => repository.findThisDeviceOffers()!.add(extra),
        throwsUnsupportedError,
      );
    }
  });

  test(
    'test_list_runners_property_changes_keep_the_order_and_count',
    () async {
      final Random random = seededRandom(66104);

      for (int i = 0; i < propertyIterations; i += 1) {
        final List<Runner> runners = randomDistinctRunners(random);
        final FakeRunnerRepository repository = buildRunnerRepository(
          runners: runners,
          offers: null,
          problem: null,
        );
        if (runners.isEmpty) {
          expect(repository.listRunners(), isEmpty);
          continue;
        }

        await pauseOrResumeRandomRunners(
          random,
          seeded: (runners: runners, repository: repository),
          longestSequence: _longestSequence,
        );

        final List<DeviceId> listed = <DeviceId>[
          for (final Runner runner in repository.listRunners())
            runner.deviceId,
        ];
        final List<DeviceId> seeded = <DeviceId>[
          for (final Runner runner in runners) runner.deviceId,
        ];
        expect(listed, seeded);
      }
    },
  );

  test('test_list_runners_property_only_the_changed_runner_differs', () async {
    await checkEachNonEmptyRunnerSeeding(
      seed: 66105,
      check: _checkOnlyTheChangedRunnerDiffers,
    );
  });

  test(
    'test_list_runners_property_offer_choices_leave_runners_alone',
    () async {
      final Random random = seededRandom(66112);

      for (int i = 0; i < propertyIterations; i += 1) {
        final List<Runner> runners = randomDistinctRunners(random);
        final FakeRunnerRepository repository = buildRunnerRepository(
          runners: runners,
          offers: randomPlaceOffers(random),
          problem: null,
        );

        await repository.chooseAgentOffers(randomPlaceChoice(random));

        expect(
          describeRunners(repository.listRunners()),
          describeRunners(runners),
        );
      }
    },
  );

  test('test_find_runner_property_finds_exactly_the_listed_runners', () {
    final Random random = seededRandom(66106);

    for (int i = 0; i < propertyIterations; i += 1) {
      final FakeRunnerRepository repository = buildRandomRunnerRepository(
        random,
      );

      for (final Runner listed in repository.listRunners()) {
        expect(repository.findRunner(listed.deviceId), same(listed));
      }
    }
  });

  test('test_find_runner_property_unknown_devices_are_not_found', () {
    final Random random = seededRandom(66107);

    for (int i = 0; i < propertyIterations; i += 1) {
      final FakeRunnerRepository repository = buildRandomRunnerRepository(
        random,
      );
      final DeviceId unknown = randomUnknownDeviceId(random);

      expect(
        () => repository.findRunner(unknown),
        throwsA(
          isA<RecordNotFound>().having(
            (RecordNotFound error) => error.identifier,
            'identifier',
            unknown.value,
          ),
        ),
      );
    }
  });

  test('test_find_runner_property_shows_the_latest_change', () async {
    await checkEachNonEmptyRunnerSeeding(
      seed: 66108,
      check: _checkFoundRunnersShowTheLatestChange,
    );
  });
}
