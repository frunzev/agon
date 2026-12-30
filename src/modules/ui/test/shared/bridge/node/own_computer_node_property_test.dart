import 'dart:convert';
import 'dart:math';

import 'package:agent_orchestration/features/main_window/startup/node_start_configuration.dart';
import 'package:agent_orchestration/shared/bridge/native/node_entry_point.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../support/own_computer_node.dart';
import '../support/scripted_node_transport.dart';
import 'support/random_start_configurations.dart';

const String _networkField = 'link_network';
const String _ownNetwork = 'this_computer';
const String _everyNetwork = 'every_network';

String _answerStarted(String _) => encodeSuccessReply(null);

void main() {
  test('test_keep_on_this_computer_property_changes_only_the_network', () {
    final Random random = seededRandom(8311);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Map<String, Object?> settings = randomStartConfiguration(random)
          .toJson();
      final Map<String, Object?> openSettings = <String, Object?>{
        ...settings,
        if (random.nextBool()) _networkField: _everyNetwork,
      };

      final Map<String, Object?> kept = keepOnThisComputer(openSettings);

      expect(kept[_networkField], _ownNetwork);
      expect(kept, <String, Object?>{...settings, _networkField: _ownNetwork});
    }
  });

  test(
    'test_start_node_on_this_computer_property_opens_no_other_network',
    () async {
      final Random random = seededRandom(8312);

      for (int i = 0; i < propertyIterations; i += 1) {
        final NodeStartConfiguration configuration = randomStartConfiguration(
          random,
        );
        final ScriptedNodeTransport transport = ScriptedNodeTransport(
          answer: _answerStarted,
        );

        await startNodeOnThisComputer(
          transport: transport,
          configuration: configuration,
        );

        final RecordedExchange start = transport.exchanges.single;
        expect(start.entryPoint, NodeEntryPoint.start);
        expect(
          jsonDecode(start.inputJson),
          keepOnThisComputer(configuration.toJson()),
        );
      }
    },
  );
}
