import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:flutter/foundation.dart';

@immutable
final class AttachedFile {
  const AttachedFile({required this.id, required this.name});

  factory AttachedFile.fromJson(Object? json) {
    final JsonObject fields = decodeObject(json);
    return AttachedFile(
      id: readField(fields, 'id', decodeText),
      name: readField(fields, 'name', decodeText),
    );
  }

  final String id;
  final String name;

  @override
  bool operator ==(Object other) {
    return other is AttachedFile && other.id == id && other.name == name;
  }

  @override
  int get hashCode => Object.hash(id, name);
}
