import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';

enum UnconfirmedKind implements WireNamed {
  workspaceApprovals('workspace_approvals'),
  workspaceProtection('workspace_protection'),
  project('project'),
  rule('rule'),
  skill('skill'),
  task('task');

  UnconfirmedKind(this.wireName);

  @override
  final String wireName;

  static UnconfirmedKind decode(Object? json) => decodeWireName(values, json);
}

final class UnconfirmedFact implements JsonEncodable {
  const UnconfirmedFact({required this.label, required this.text});

  factory UnconfirmedFact.fromJson(Object? json) {
    final JsonObject fields = decodeObject(json);
    return UnconfirmedFact(
      label: readField(fields, 'label', decodeText),
      text: readField(fields, 'text', decodeText),
    );
  }

  final String label;
  final String text;

  @override
  JsonObject toJson() {
    return <String, Object?>{'label': label, 'text': text};
  }
}

final class UnconfirmedItem implements JsonEncodable {
  UnconfirmedItem({
    required this.kind,
    required this.itemId,
    required this.name,
    required this.isFinished,
    required List<UnconfirmedFact> facts,
    required this.fingerprint,
  }) : facts = List<UnconfirmedFact>.unmodifiable(facts);

  factory UnconfirmedItem.fromJson(Object? json) {
    final JsonObject fields = decodeObject(json);
    return UnconfirmedItem(
      kind: readField(fields, 'kind', UnconfirmedKind.decode),
      itemId: readField(fields, 'item_id', decodeText),
      name: readField(fields, 'name', decodeText),
      isFinished: readField(fields, 'is_finished', decodeFlag),
      facts: readListField(fields, 'facts', UnconfirmedFact.fromJson),
      fingerprint: readField(fields, 'fingerprint', decodeText),
    );
  }

  final UnconfirmedKind kind;
  final String itemId;
  final String name;
  final bool isFinished;
  final List<UnconfirmedFact> facts;
  final String fingerprint;

  @override
  JsonObject toJson() {
    return <String, Object?>{
      'kind': kind.wireName,
      'item_id': itemId,
      'name': name,
      'is_finished': isFinished,
      'facts': encodeList(facts),
      'fingerprint': fingerprint,
    };
  }
}
