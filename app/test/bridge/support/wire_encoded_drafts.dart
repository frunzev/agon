import 'package:agent_orchestration/bridge/codecs/item_draft_values.dart';
import 'package:agent_orchestration/bridge/codecs/json_values.dart';

final class KindedDraftedItem implements JsonEncodable {
  const KindedDraftedItem({required this.item, required this.kind});

  final DraftedItem item;
  final DraftKind kind;

  @override
  JsonObject toJson() => encodeDraftedItem(item, kind);
}

JsonEncodable decodeKindedDraftedItem(Object? json) {
  return KindedDraftedItem(
    item: decodeDraftedItem(json),
    kind: readDraftKind(json),
  );
}
