import 'dart:math';

import 'package:agent_orchestration/bridge/codecs/drafting_task_views.dart';
import 'package:agent_orchestration/bridge/codecs/item_draft_values.dart';
import 'package:agent_orchestration/bridge/codecs/json_values.dart';

import '../../support/item_draft_command_shapes.dart';
import '../../support/random_work_json.dart';
import '../../support/wire_encoded_drafts.dart';
import 'codec_rows.dart';

const List<ConstructorRow> itemDraftConstructorRows = <ConstructorRow>[
  ConstructorRow(
    encodable: EncodableRow(
      typeName: 'drafting_task_view',
      buildJson: randomDraftingTaskViewJson,
      decode: DraftingTaskView.fromJson,
    ),
    rebuild: _rebuildDraftingTaskView,
  ),
  ConstructorRow(
    encodable: EncodableRow(
      typeName: 'workflow_agent_task_view',
      buildJson: randomWorkflowAgentTaskJson,
      decode: WorkflowAgentTaskView.fromJson,
    ),
    rebuild: _rebuildWorkflowAgentTaskView,
  ),
  ConstructorRow(
    encodable: itemDraftStatusRow,
    rebuild: _rebuildItemDraftStatus,
  ),
  ConstructorRow(
    encodable: EncodableRow(
      typeName: 'item_draft_working',
      buildJson: randomItemDraftWorkingJson,
      decode: ItemDraftStatus.fromJson,
    ),
    rebuild: _rebuildItemDraftStatus,
  ),
  ConstructorRow(
    encodable: EncodableRow(
      typeName: 'item_draft_done',
      buildJson: randomItemDraftDoneJson,
      decode: ItemDraftStatus.fromJson,
    ),
    rebuild: _rebuildItemDraftStatus,
  ),
];

const List<EncodableRow> itemDraftEncodableRows = <EncodableRow>[
  itemDraftRow,
  EncodableRow(
    typeName: 'work_item_draft',
    buildJson: randomWorkDraftJson,
    decode: decodeKindedDraftedItem,
  ),
  EncodableRow(
    typeName: 'skill_item_draft',
    buildJson: randomSkillDraftJson,
    decode: decodeKindedDraftedItem,
  ),
  EncodableRow(
    typeName: 'rule_item_draft',
    buildJson: randomRuleDraftJson,
    decode: decodeKindedDraftedItem,
  ),
];

const EncodableRow itemDraftRow = EncodableRow(
  typeName: 'item_draft',
  buildJson: randomItemDraftJson,
  decode: decodeKindedDraftedItem,
);

const EncodableRow itemDraftStatusRow = EncodableRow(
  typeName: 'item_draft_status',
  buildJson: randomItemDraftStatusJson,
  decode: ItemDraftStatus.fromJson,
);

Object? randomItemDraftWorkingJson(Random random) {
  return randomJsonOfKind<ItemDraftWorking>(
    random: random,
    buildJson: randomItemDraftStatusJson,
    decode: ItemDraftStatus.fromJson,
  );
}

Object? randomItemDraftDoneJson(Random random) {
  return randomJsonOfKind<ItemDraftDone>(
    random: random,
    buildJson: randomItemDraftStatusJson,
    decode: ItemDraftStatus.fromJson,
  );
}

JsonEncodable _rebuildDraftingTaskView(JsonEncodable value) {
  final DraftingTaskView view = value as DraftingTaskView;
  return DraftingTaskView(taskId: view.taskId, drafter: view.drafter);
}

JsonEncodable _rebuildWorkflowAgentTaskView(JsonEncodable value) {
  final WorkflowAgentTaskView view = value as WorkflowAgentTaskView;
  return WorkflowAgentTaskView(
    workflowId: view.workflowId,
    taskId: view.taskId,
    drafter: view.drafter,
  );
}

JsonEncodable _rebuildItemDraftStatus(JsonEncodable value) {
  final ItemDraftStatus status = value as ItemDraftStatus;
  return switch (status) {
    ItemDraftWorking() => const ItemDraftWorking(),
    ItemDraftDone() => ItemDraftDone(
      kind: status.kind,
      draft: status.draft,
      problems: status.problems,
    ),
  };
}
