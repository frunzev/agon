import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';

import '../../support/node_json_primitives.dart';

const int _largestKindAttempts = 1000;

final class EncodableRow {
  const EncodableRow({
    required this.typeName,
    required this.buildJson,
    required this.decode,
  });

  final String typeName;
  final NodeJsonBuilder buildJson;
  final JsonValueDecoder<JsonEncodable> decode;

  JsonEncodable buildValue(Random random) => decode(buildJson(random));
}

Object? randomJsonOfKind<Kind>({
  required Random random,
  required NodeJsonBuilder buildJson,
  required JsonValueDecoder<Object?> decode,
}) {
  for (int attempt = 0; attempt < _largestKindAttempts; attempt += 1) {
    final Object? json = buildJson(random);
    final Object? decodedValue = decode(json);
    if (decodedValue is Kind) {
      return json;
    }
  }
  throw StateError('the generator never built the wanted kind');
}
