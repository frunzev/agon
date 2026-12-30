import 'dart:convert';
import 'dart:math';

import 'package:agent_orchestration/features/main_window/startup/node_app_start.dart';
import 'package:agent_orchestration/shared/background/runner_presence.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/bridge/node/node_command_channel.dart';
import 'package:agent_orchestration/shared/data/clock.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';
import 'package:agent_orchestration/shared/data/repository/app_server_unreachable.dart';
import 'package:agent_orchestration/shared/data/rules/device_roles.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../shared/bridge/support/random_account_json.dart';
import '../../../shared/bridge/support/random_catalog_json.dart';
import '../../../shared/bridge/support/scripted_node_transport.dart';
import '../../../shared/bridge/support/wire_json_edits.dart';
import '../../../shared/data/node_backed/support/node_dependencies_building.dart';
import '../../../shared/data/node_backed/support/simulated_server_group.dart';
import '../../../support/fixed_qr_code_scanner.dart';
import '../../../support/random_inputs.dart';
import '../../../support/recording_runner_presence.dart';

const int _startIterations = 10;
const String _listCommandPrefix = 'list_';

final class _EmptyAccountNode {
  _EmptyAccountNode({required this.account, required this.isServerReachable});

  JsonObject? account;
  final bool isServerReachable;
  final List<String> receivedCommands = <String>[];

  JsonObject? _describeDevice() {
    final JsonObject? knownAccount = account;
    if (knownAccount == null) {
      return null;
    }
    return decodeObject(knownAccount['device']);
  }

  List<Object?> _listDevices() {
    final JsonObject? device = _describeDevice();
    if (device == null) {
      return const <Object?>[];
    }
    return <Object?>[
      <String, Object?>{
        'device': device,
        'is_this_device': true,
        'workspace_names': const <Object?>[],
        'peer_address_verified': true,
      },
    ];
  }

  String answer(String inputJson) {
    final JsonObject command = decodeObject(jsonDecode(inputJson));
    final String name = readField(command, 'command', decodeText);
    receivedCommands.add(name);

    return encodeSuccessReply(switch (name) {
      'status' => <String, Object?>{
        'server_address': null,
        'server_reachable': isServerReachable,
        'device_id': _describeDevice()?['id'],
        'account': account,
        'pending_join': null,
        'app_servers': describeStandaloneServer(),
        'offline_devices': const <Object?>[],
        'answering_devices': const <Object?>[],
      },
      'poll_events' => <String, Object?>{
        'changes': const <Object?>[],
        'notifications': const <Object?>[],
        'latest_sequence': 0,
      },
      'list_approvals' => const <String, Object?>{
        'waiting_count': 0,
        'approvals': <Object?>[],
      },
      'list_tasks' => const <String, Object?>{
        'summary': <String, Object?>{
          'to_do': 0,
          'running': 0,
          'waiting_for_approval': 0,
          'failed': 0,
          'done': 0,
        },
        'summary_text': '',
        'tasks': <Object?>[],
      },
      'list_runners' => const <String, Object?>{
        'summary': <String, Object?>{'online_count': 0, 'free_slot_count': 0},
        'summary_text': '',
        'runners': <Object?>[],
        'this_device_problem': null,
        'this_device_settings': null,
        'this_device_offers': null,
      },
      'list_devices' => _listDevices(),
      'agent_catalog' => const <String, Object?>{'agents': <Object?>[]},
      _ => name.startsWith(_listCommandPrefix) ? const <Object?>[] : null,
    });
  }
}

JsonObject _randomAccountWithRole(Random random, DeviceRole role) {
  return replaceWireField(
    randomAccountSummaryJson(random),
    'device',
    replaceWireField(randomDeviceJson(random), 'role', role.wireName),
  );
}

NodeDependencies _buildNodeDependencies(
  NodeCommandChannel channel,
  RunnerPresence? runnerPresence,
) {
  return buildDependenciesWith(channel, (
    clock: const SystemClock(),
    qrCodeScanner: FixedQrCodeScanner(null),
    runnerPresence: runnerPresence,
  ));
}

void main() {
  test('test_start_app_on_node_property_an_account_opens_tasks', () async {
    final Random random = seededRandom(95221);

    for (int i = 0; i < _startIterations; i += 1) {
      final DeviceRole role = pickOne(random, DeviceRole.values);
      final _EmptyAccountNode simulated = _EmptyAccountNode(
        account: _randomAccountWithRole(random, role),
        isServerReachable: true,
      );
      final NodeCommandChannel channel = NodeCommandChannel(
        transport: ScriptedNodeTransport(answer: simulated.answer),
      );
      final NodeDependencies nodeDependencies = _buildNodeDependencies(
        channel,
        null,
      );

      final StartedApp started = await startAppOnNode(
        channel: channel,
        nodeDependencies: nodeDependencies,
      );
      await nodeDependencies.synchronization.stop();

      expect(started.navigation.routes, const <AppRoute>[
        SectionRoute(AppSection.tasks),
      ]);
      expect(started.dependencies, same(nodeDependencies.app));
      expect(started.runningNode, isNotNull);
      expect(simulated.receivedCommands, contains('list_devices'));
    }
  });

  test('test_start_app_on_node_property_a_silent_server_ends_the_start_at_'
      'once', () async {
    final Random random = seededRandom(95223);

    for (int i = 0; i < _startIterations; i += 1) {
      final DeviceRole role = pickOne(random, DeviceRole.values);
      final _EmptyAccountNode simulated = _EmptyAccountNode(
        account: _randomAccountWithRole(random, role),
        isServerReachable: false,
      );
      final NodeCommandChannel channel = NodeCommandChannel(
        transport: ScriptedNodeTransport(answer: simulated.answer),
      );
      final RecordedRunnerPresence runnerPresence = RecordedRunnerPresence(
        isStartAtLoginChosen: true,
      );

      final Future<StartedApp> start = startAppOnNode(
        channel: channel,
        nodeDependencies: _buildNodeDependencies(
          channel,
          runnerPresence.presence,
        ),
      );

      await expectLater(start, throwsA(isA<AppServerUnreachable>()));
      expect(simulated.receivedCommands, const <String>['status']);
      expect(runnerPresence.isKeptInBackground, roleRunsTasks(role));
    }
  });

  test('test_start_app_on_node_property_a_new_account_starts_the_device_'
      'work', () async {
    final Random random = seededRandom(95222);

    for (int i = 0; i < _startIterations; i += 1) {
      final DeviceRole role = pickOne(random, DeviceRole.values);
      final _EmptyAccountNode simulated = _EmptyAccountNode(
        account: null,
        isServerReachable: random.nextBool(),
      );
      final NodeCommandChannel channel = NodeCommandChannel(
        transport: ScriptedNodeTransport(answer: simulated.answer),
      );
      final RecordedRunnerPresence runnerPresence = RecordedRunnerPresence(
        isStartAtLoginChosen: true,
      );
      final NodeDependencies nodeDependencies = _buildNodeDependencies(
        channel,
        runnerPresence.presence,
      );
      final StartedApp started = await startAppOnNode(
        channel: channel,
        nodeDependencies: nodeDependencies,
      );
      expect(simulated.receivedCommands, isNot(contains('list_devices')));

      simulated.account = _randomAccountWithRole(random, role);
      started.navigation.openSection(const SectionRoute(AppSection.tasks));
      await pumpEventQueue();
      await nodeDependencies.synchronization.stop();

      expect(simulated.receivedCommands, contains('list_devices'));
      expect(runnerPresence.isKeptInBackground, roleRunsTasks(role));
    }
  });
}
