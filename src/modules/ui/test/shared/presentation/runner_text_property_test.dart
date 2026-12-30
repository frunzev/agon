import 'dart:math';

import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:agent_orchestration/shared/data/rules/runner_reach.dart';
import 'package:agent_orchestration/shared/presentation/device_names.dart';
import 'package:agent_orchestration/shared/presentation/runner_text.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/gallery/gallery_devices.dart';
import '../../support/random_inputs.dart';
import '../../support/sample_runners.dart';

final RegExp _fleetPattern = RegExp(
  r'^(\d+) of (\d+) online · (\d+) free (slot|slots)$',
);
final RegExp _reachablePattern = RegExp(r'^(\d+) of (\d+) reachable$');

Runner _withSlots(Runner runner, {required int total, required int busy}) {
  return Runner(
    deviceId: runner.deviceId,
    labels: runner.labels,
    slotsTotal: total,
    slotsBusy: busy,
    link: runner.link,
    online: true,
    acceptingNewRuns: true,
    offers: runner.offers,
    allowedHosts: runner.allowedHosts,
  );
}

List<Runner> _shuffled(Random random, List<Runner> runners) {
  final List<Runner> shuffled = <Runner>[...runners];
  shuffled.shuffle(random);
  return shuffled;
}

void main() {
  test('test_describe_runner_fleet_property_one_free_slot_is_singular', () {
    final Random random = seededRandom(930903);
    for (int i = 0; i < propertyIterations; i += 1) {
      final int total = 1 + random.nextInt(5);
      final Runner single = _withSlots(
        randomRunner(random),
        total: total,
        busy: total - 1,
      );

      final String fleet = describeRunnerFleet(<Runner>[single]);

      expect(fleet, '1 of 1 online · 1 free slot');
    }
    expect(
      describeRunnerFleet(const <Runner>[]),
      '0 of 0 online · 0 free slots',
    );
  });

  test('test_describe_runner_fleet_property_counts_stay_within_bounds', () {
    final Random random = seededRandom(930904);
    for (int i = 0; i < propertyIterations; i += 1) {
      final List<Runner> runners = randomRunners(random);

      final RegExpMatch match = _fleetPattern.firstMatch(
        describeRunnerFleet(runners),
      )!;

      final int online = int.parse(match.group(1)!);
      final int freeSlots = int.parse(match.group(3)!);
      expect(online, inInclusiveRange(0, runners.length));
      expect(int.parse(match.group(2)!), runners.length);
      expect(freeSlots, countFreeSlots(runners));
      expect(match.group(4), freeSlots == 1 ? 'slot' : 'slots');
    }
  });

  test('test_describe_runner_fleet_property_order_does_not_matter', () {
    final Random random = seededRandom(930905);
    for (int i = 0; i < propertyIterations; i += 1) {
      final List<Runner> runners = randomRunners(random);

      expect(
        describeRunnerFleet(_shuffled(random, runners)),
        describeRunnerFleet(runners),
      );
    }
  });

  test('test_describe_reachable_runners_property_counts_the_reachable', () {
    final Random random = seededRandom(930906);
    for (int i = 0; i < propertyIterations; i += 1) {
      final List<Runner> runners = randomRunners(random);
      final AppServerStatus server = randomServerStatusFor(random, runners);
      int expected = 0;
      for (final Runner runner in runners) {
        final RunnerReach reach = findRunnerReach(
          runner: runner,
          server: server,
        );
        if (reach == RunnerReach.reachable) {
          expected += 1;
        }
      }

      final RegExpMatch match = _reachablePattern.firstMatch(
        describeReachableRunners(runners: runners, server: server),
      )!;

      expect(int.parse(match.group(1)!), expected);
      expect(int.parse(match.group(2)!), runners.length);
    }
  });

  test('test_describe_reachable_runners_property_order_does_not_matter', () {
    final Random random = seededRandom(930907);
    for (int i = 0; i < propertyIterations; i += 1) {
      final List<Runner> runners = randomRunners(random);

      final AppServerStatus server = randomServerStatusFor(random, runners);

      expect(
        describeReachableRunners(
          runners: _shuffled(random, runners),
          server: server,
        ),
        describeReachableRunners(runners: runners, server: server),
      );
    }
  });

  test('test_describe_server_outage_property_names_exactly_who_waits', () {
    final Random random = seededRandom(930909);

    for (int i = 0; i < propertyIterations; i += 1) {
      final DeviceNames deviceNames = DeviceNames(<Device>[
        for (final Device device in galleryDevices)
          if (random.nextBool()) device,
      ]);
      final List<Runner> runners = randomRunners(random);
      final AppServerStatus server = randomServerStatusFor(random, runners);
      final Set<DeviceId> waitingIds = <DeviceId>{
        for (final Runner runner in runners)
          if (findRunnerReach(runner: runner, server: server) ==
              RunnerReach.unreachable)
            runner.deviceId,
      };

      final String outage = describeServerOutage(
        runners: runners,
        server: server,
        deviceNames: deviceNames,
      );

      expect(outage, startsWith(serverDownNotice));
      expect(outage == serverDownNotice, waitingIds.isEmpty);
      for (final Device device in galleryDevices) {
        final String shownName = deviceNames.describeDevice(device.id);
        expect(outage.contains(shownName), waitingIds.contains(device.id));
      }
    }
  });
}
