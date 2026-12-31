import 'dart:math';

import 'package:agent_orchestration/shared/data/models/agent_place.dart';
import 'package:agent_orchestration/shared/presentation/agent_place_text.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import 'support/plain_shown_text.dart';

const String _sandboxWord = 'sandbox';
const int _largestOfferCount = 6;

typedef _PlaceText = String Function(AgentPlace place);

List<AgentPlace> _randomOffers(Random random) {
  final int offerCount = random.nextInt(_largestOfferCount + 1);
  final List<AgentPlace> offers = <AgentPlace>[];
  for (int i = 0; i < offerCount; i += 1) {
    offers.add(pickOne(random, AgentPlace.values));
  }
  return offers;
}

void _expectPlainLabelPerPlace(int seed, _PlaceText describePlace) {
  final Random random = seededRandom(seed);
  final Set<String> labels = <String>{};

  for (int i = 0; i < propertyIterations; i += 1) {
    final AgentPlace place = pickOne(random, AgentPlace.values);

    final String label = describePlace(place);

    expectPlainLabel(label);
    expect(describePlace(place), label);
    labels.add(label);
  }

  expect(labels.length, AgentPlace.values.length);
}

void main() {
  test('test_describe_task_place_title_property_is_a_plain_label_unique_'
      'per_place', () {
    _expectPlainLabelPerPlace(91301, describeTaskPlaceTitle);
  });

  test('test_describe_task_place_detail_property_warns_only_outside_the_'
      'sandbox', () {
    for (final AgentPlace place in AgentPlace.values) {
      final String detail = describeTaskPlaceDetail(place);

      expectPlainLabel(detail);
      expect(detail.contains('dangerous'), place == AgentPlace.localProcess);
      expect(
        detail.contains('virtual machine'),
        place == AgentPlace.container,
      );
    }
  });

  test('test_sandbox_texts_property_name_the_danger_and_the_machine', () {
    for (final String text in <String>[
      sandboxOnText,
      sandboxOffText,
      sandboxMeaningText,
      sandboxDangerText,
    ]) {
      expectPlainSentences(text);
      expect(text, contains('this computer'));
    }
    expect(sandboxMeaningText, contains('Docker Sandboxes'));
    expect(sandboxDangerTitle, contains('very, very dangerous'));
  });

  test('test_describe_runner_offers_property_ignores_order_and_repeats', () {
    final Random random = seededRandom(91304);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<AgentPlace> offers = _randomOffers(random);
      final List<AgentPlace> distinctOffers = offers.toSet().toList();
      final List<AgentPlace> reversedOffers = offers.reversed.toList();

      final String described = describeRunnerOffers(offers);

      expectPlainLabel(described);
      expect(describeRunnerOffers(distinctOffers), described);
      expect(describeRunnerOffers(reversedOffers), described);
    }
  });

  test('test_describe_runner_offers_property_both_offers_join_the_single_'
      'ones', () {
    final String containerOnly = describeRunnerOffers(<AgentPlace>[
      AgentPlace.container,
    ]);
    final String localOnly = describeRunnerOffers(<AgentPlace>[
      AgentPlace.localProcess,
    ]);

    final String bothOffers = describeRunnerOffers(AgentPlace.values);

    expect(bothOffers, '$containerOnly or ${lowerFirstLetter(localOnly)}');
    expect(describeRunnerOffers(<AgentPlace>[]), isNot(containerOnly));
    expect(describeRunnerOffers(<AgentPlace>[]), isNot(localOnly));
  });

  test('test_describe_missing_place_title_property_is_a_plain_label_unique_'
      'per_place', () {
    _expectPlainLabelPerPlace(91305, describeMissingPlaceTitle);
  });

  test('test_describe_missing_place_title_property_names_the_sandbox_only_'
      'for_it', () {
    for (final AgentPlace place in AgentPlace.values) {
      final String title = describeMissingPlaceTitle(place);

      expect(title.contains(_sandboxWord), place == AgentPlace.container);
    }
  });

  test('test_describe_missing_place_detail_property_is_plain_sentences', () {
    final Random random = seededRandom(91306);

    for (int i = 0; i < propertyIterations; i += 1) {
      final AgentPlace place = pickOne(random, AgentPlace.values);

      final String detail = describeMissingPlaceDetail(place);

      expectPlainSentences(detail);
      expect(describeMissingPlaceDetail(place), detail);
    }
  });

  test('test_describe_missing_place_detail_property_names_where_agents_'
      'run', () {
    for (final AgentPlace place in AgentPlace.values) {
      final String detail = describeMissingPlaceDetail(place);

      expect(detail.contains(_sandboxWord), place == AgentPlace.container);
    }
  });
}
