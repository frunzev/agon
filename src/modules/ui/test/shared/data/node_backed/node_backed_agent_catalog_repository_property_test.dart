import 'dart:convert';
import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/change_values.dart'
    as node;
import 'package:agent_orchestration/shared/data/node_backed.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../bridge/support/agent_catalog_encoding.dart';
import '../../bridge/support/random_agent_choice_json.dart';
import '../../bridge/support/scripted_node_transport.dart';
import 'support/simulated_node_replies.dart';

void main() {
  test('test_load_property_shows_the_catalogue_of_the_node', () async {
    final Random random = seededRandom(91061);
    for (int i = 0; i < propertyIterations; i += 1) {
      final Map<String, Object?> catalogJson = randomAgentCatalogJson(random);
      final List<String> receivedCommands = <String>[];
      final NodeBackedAgentCatalogRepository repository =
          NodeBackedAgentCatalogRepository(
            channel: buildSimulatedChannel((String commandJson) {
              receivedCommands.add(commandJson);
              return encodeSuccessReply(catalogJson);
            }),
          );
      expect(repository.catalog.offers, isEmpty);

      await repository.load();
      await repository.applyChange(
        node.AreaChanged(area: pickOne(random, node.ChangeArea.values)),
      );

      expect(encodeAgentCatalog(repository.catalog), catalogJson);
      expect(jsonDecode(receivedCommands.single), <String, Object?>{
        'command': 'agent_catalog',
      });
      repository.dispose();
    }
  });
}
