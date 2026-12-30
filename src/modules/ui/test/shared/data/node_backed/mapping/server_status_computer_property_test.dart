import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/account_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/server_group_values.dart'
    as node;
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:agent_orchestration/shared/data/node_backed/mapping.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../../support/random_inputs.dart';
import '../../../bridge/support/hostile_texts.dart';
import '../../../bridge/support/random_account_json.dart';
import '../../../bridge/support/random_moments.dart';
import '../../../bridge/support/random_typed_values.dart';

const Duration _retryInterval = Duration(seconds: 10);

node.AppServerView _buildServer(
  DeviceId deviceId,
  node.ServerStanding standing,
) {
  return node.AppServerView(
    deviceId: deviceId,
    standing: standing,
    copy: null,
  );
}

node.StatusView _randomViewOfServerOn(
  Random random, {
  required DeviceId ownDeviceId,
  required DeviceId serverDeviceId,
}) {
  final node.AppServersView appServers = node.AppServersView(
    servers: <node.AppServerView>[
      _buildServer(randomDeviceId(random), node.ServerStanding.backup),
      _buildServer(serverDeviceId, node.ServerStanding.active),
    ],
    thisDevice: pickOne(random, node.ThisDeviceStanding.values),
    canKeepBackup: random.nextBool(),
  );
  return node.StatusView.fromJson(<String, Object?>{
    ...randomStatusViewJson(random),
    'server_address': randomHostileText(random),
    'device_id': ownDeviceId.value,
    'app_servers': appServers.toJson(),
  });
}

void main() {
  test(
    'test_map_app_server_status_from_node_property_names_another_computer',
    () {
      final Random random = seededRandom(73908);

      for (int i = 0; i < propertyIterations; i += 1) {
        final DeviceId ownDeviceId = randomDeviceId(random);
        final bool runsHere = random.nextBool();
        final DeviceId serverDeviceId = runsHere
            ? ownDeviceId
            : randomDeviceId(random);

        final AppServerStatus? status = mapAppServerStatusFromNode(
          _randomViewOfServerOn(
            random,
            ownDeviceId: ownDeviceId,
            serverDeviceId: serverDeviceId,
          ),
          previous: null,
          observedAt: randomPreciseMoment(random),
          retryInterval: _retryInterval,
        );

        expect(status?.deviceId, runsHere ? isNull : serverDeviceId);
      }
    },
  );
}
