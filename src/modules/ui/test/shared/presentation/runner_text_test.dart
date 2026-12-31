import 'dart:math';

import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:agent_orchestration/shared/presentation/agent_place_text.dart';
import 'package:agent_orchestration/shared/presentation/runner_text.dart';
import 'package:agent_orchestration/shared/presentation/time_phrases.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/gallery/gallery_runners.dart';
import '../../support/random_inputs.dart';
import '../../support/sample_runners.dart';

void main() {
  test('test_count_free_slots_property_bounded_by_reachable_totals', () {
    final Random random = seededRandom(9408);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<Runner> runners = randomRunners(random);
      final int freeSlots = countFreeSlots(runners);
      int onlineTotal = 0;
      for (final Runner runner in runners) {
        if (runner.online) {
          onlineTotal += runner.slotsTotal;
        }
      }

      expect(freeSlots, inInclusiveRange(0, onlineTotal));
    }
    expect(countFreeSlots(galleryRunners), 5);
  });

  test('test_describe_runner_fleet_property_counts_online_of_total', () {
    final Random random = seededRandom(9409);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<Runner> runners = randomRunners(random);
      final int online = runners
          .where((Runner runner) => runner.online)
          .length;
      final String fleet = describeRunnerFleet(runners);

      expect(fleet, startsWith('$online of ${runners.length} online · '));
      expect(fleet, endsWith(countFreeSlots(runners) == 1 ? 'slot' : 'slots'));
    }
    expect(
      describeRunnerFleet(galleryRunners),
      '3 of 4 online · 5 free slots',
    );
  });

  test('test_describe_runner_offers_property_every_offer_set_is_distinct', () {
    final Random random = seededRandom(9410);
    final Set<String> allTexts = <String>{};
    for (int i = 0; i < propertyIterations; i += 1) {
      final List<AgentPlace> offers = <AgentPlace>[
        for (final AgentPlace place in AgentPlace.values)
          if (random.nextBool()) place,
      ];
      final List<AgentPlace> reversed = offers.reversed.toList();

      final String described = describeRunnerOffers(offers);

      expect(describeRunnerOffers(reversed), described);
      expect(
        described.contains('sandbox'),
        offers.contains(AgentPlace.container),
      );
      expect(
        described.contains('computer'),
        offers.contains(AgentPlace.localProcess),
      );
      allTexts.add(described);
    }
    expect(allTexts.length, 4);
  });

  test('test_describe_server_retry_property_clock_and_interval', () {
    final Random random = seededRandom(9413);

    for (int i = 0; i < propertyIterations; i += 1) {
      final DateTime lastConnectedAt = randomLocalMoment(random);
      final int seconds = 1 + random.nextInt(120);
      final AppServerStatus status = AppServerStatus(
        address: 'relay.acme.dev',
        state: AppServerState.unreachable,
        lastConnectedAt: lastConnectedAt,
        retryInterval: Duration(seconds: seconds),
      );

      final String unit = seconds == 1 ? 'second' : 'seconds';
      expect(
        describeServerRetry(status),
        'Last connected ${formatClockTime(lastConnectedAt)} · '
        'trying every $seconds $unit',
      );
    }
  });
}
