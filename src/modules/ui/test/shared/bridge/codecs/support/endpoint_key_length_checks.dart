import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/account_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../../support/random_inputs.dart';
import '../../support/node_json_primitives.dart';
import '../../support/random_account_json.dart';
import '../../support/wire_json_edits.dart';

const String _endpointKeyField = 'endpoint_public_key';

typedef RandomKeyLength = int Function(Random random);

void expectWrongEndpointKeyLengthsRejected({
  required int seed,
  required RandomKeyLength randomWrongLength,
}) {
  final Random random = seededRandom(seed);

  for (int i = 0; i < propertyIterations; i += 1) {
    final int length = randomWrongLength(random);
    final JsonObject brokenJson = replaceWireField(
      randomPeerAddressJson(random),
      _endpointKeyField,
      randomBytesOfLength(random, length),
    );

    expect(
      () => PeerAddress.fromJson(brokenJson),
      throwsFormatException,
      reason: 'a key of $length bytes',
    );
  }
}
