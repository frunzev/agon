import 'dart:math';

import 'package:agent_orchestration/shared/data/models/network_reach.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import 'support/network_reach_node.dart';

const String _typePrefix = 'test_node_backed_network_reach_repository';

void main() {
  test('${_typePrefix}_read_network_reach_property_tells_what_the_node_'
      'saved', () async {
    final Random random = seededRandom(1810301);
    for (int i = 0; i < propertyIterations; i += 1) {
      final NetworkReach saved = pickOne(random, NetworkReach.values);
      final NetworkReachNode node = NetworkReachNode(savedReach: saved);

      final NetworkReach read = await NodeBackedNetworkReachRepository(
        channel: node.channel,
      ).readNetworkReach();

      expect(read, saved);
      expect(node.commandNames, <String>[readNetworkReachCommand]);
    }
  });

  test('${_typePrefix}_choose_network_reach_property_the_last_choice_'
      'stays', () async {
    final Random random = seededRandom(1810302);
    for (int i = 0; i < propertyIterations; i += 1) {
      final NetworkReachNode node = NetworkReachNode(
        savedReach: pickOne(random, NetworkReach.values),
      );
      NetworkReach lastChoice = node.savedReach;
      for (int j = 0; j < random.nextInt(4); j += 1) {
        lastChoice = pickOne(random, NetworkReach.values);
        await NodeBackedNetworkReachRepository(channel: node.channel)
            .chooseNetworkReach(lastChoice);
      }

      final NetworkReach read = await NodeBackedNetworkReachRepository(
        channel: node.channel,
      ).readNetworkReach();

      expect(read, lastChoice);
    }
  });

  test('${_typePrefix}_choose_network_reach_property_a_failure_is_'
      'told', () async {
    final Random random = seededRandom(1810303);
    for (int i = 0; i < propertyIterations; i += 1) {
      final NetworkReach saved = pickOne(random, NetworkReach.values);
      final NetworkReachNode node = NetworkReachNode(savedReach: saved)
        ..failingCommands.add(chooseNetworkReachCommand);

      await expectLater(
        NodeBackedNetworkReachRepository(channel: node.channel)
            .chooseNetworkReach(pickOne(random, NetworkReach.values)),
        throwsStateError,
      );

      expect(node.savedReach, saved);
    }
  });

  test('${_typePrefix}_read_network_reach_property_a_failure_is_never_'
      'a_choice', () async {
    final Random random = seededRandom(1810304);
    for (int i = 0; i < propertyIterations; i += 1) {
      final NetworkReachNode node = NetworkReachNode(
        savedReach: pickOne(random, NetworkReach.values),
      )..failingCommands.add(readNetworkReachCommand);

      await expectLater(
        NodeBackedNetworkReachRepository(channel: node.channel)
            .readNetworkReach(),
        throwsStateError,
      );
    }
  });
}
