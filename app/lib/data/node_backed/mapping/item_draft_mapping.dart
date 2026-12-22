import 'package:agent_orchestration/bridge/codecs/item_draft_values.dart'
    as node;
import 'package:agent_orchestration/data/models/item_draft.dart';

ItemDraft mapItemDraftFromNode(node.ItemDraftDone done) {
  return ItemDraft(item: done.draft, problems: done.problems);
}
