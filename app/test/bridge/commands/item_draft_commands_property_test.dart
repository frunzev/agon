import 'dart:math';

import 'package:agent_orchestration/bridge/codecs/item_draft_values.dart';
import 'package:agent_orchestration/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/bridge/commands/item_draft_commands.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';

import '../../support/random_inputs.dart';
import '../support/hostile_texts.dart';
import '../support/item_draft_command_shapes.dart';
import 'support/command_reply_properties.dart';
import 'support/modelled_command_properties.dart';

const int _firstMemberSeed = 9814000;
const int _firstReplySeed = 9815000;

const List<ModelledCommandRow> _itemDraftCommandRows = <ModelledCommandRow>[
  ModelledCommandRow(
    typeName: 'draft_item_command',
    commandName: 'draft_item',
    build: _buildDraftItem,
  ),
  ModelledCommandRow(
    typeName: 'item_draft_status_command',
    commandName: 'item_draft_status',
    build: _buildItemDraftStatus,
  ),
];

const Map<DraftKind, String> _rustDraftKindNames = <DraftKind, String>{
  DraftKind.task: 'task',
  DraftKind.job: 'job',
  DraftKind.skill: 'skill',
  DraftKind.rule: 'rule',
};

typedef _ModelledDraftChange = ({
  ItemDraftChange? change,
  Object? expectedJson,
});

void main() {
  testModelledCommandRows(_itemDraftCommandRows, _firstMemberSeed);
  testCommandReplyRows(_itemDraftCommandRows, _firstReplySeed);
}

_ModelledDraftChange _randomModelledDraftChange(
  Random random,
  JsonObject draftJson,
) {
  if (random.nextBool()) {
    return (change: null, expectedJson: null);
  }
  final String note = randomHostileText(random);
  final ItemDraftChange change = ItemDraftChange(
    draft: decodeDraftedItem(draftJson),
    note: note,
  );
  return (
    change: change,
    expectedJson: <String, Object?>{'draft': draftJson, 'note': note},
  );
}

ModelledCommand _buildDraftItem(Random random) {
  final WorkspaceId workspaceId = WorkspaceId(randomHostileText(random));
  final JsonObject draftJson = randomItemDraftJson(random);
  final DraftKind kind = readDraftKind(draftJson);
  final String wish = randomHostileText(random);
  final String? startedFrom = random.nextBool()
      ? null
      : randomHostileText(random);
  final _ModelledDraftChange modelledChange = _randomModelledDraftChange(
    random,
    draftJson,
  );
  final DraftItemCommand command = DraftItemCommand(
    workspaceId: workspaceId,
    kind: kind,
    wish: wish,
    startedFrom: startedFrom,
    change: modelledChange.change,
  );
  return (
    command: command,
    givenFields: <Object?>[
      workspaceId,
      kind,
      wish,
      startedFrom,
      modelledChange.change,
    ],
    keptFields: <Object?>[
      command.workspaceId,
      command.kind,
      command.wish,
      command.startedFrom,
      command.change,
    ],
    expectedArguments: <String, Object?>{
      'workspace_id': workspaceId.value,
      'kind': _rustDraftKindNames[kind],
      'request': wish,
      'started_from': startedFrom,
      'change': modelledChange.expectedJson,
    },
  );
}

ModelledCommand _buildItemDraftStatus(Random random) {
  final WorkspaceId workspaceId = WorkspaceId(randomHostileText(random));
  final TaskId taskId = TaskId(randomHostileText(random));
  final DraftKind kind = pickOne(random, DraftKind.values);
  final ItemDraftStatusCommand command = ItemDraftStatusCommand(
    workspaceId: workspaceId,
    taskId: taskId,
    kind: kind,
  );
  return (
    command: command,
    givenFields: <Object?>[workspaceId, taskId, kind],
    keptFields: <Object?>[command.workspaceId, command.taskId, command.kind],
    expectedArguments: <String, Object?>{
      'workspace_id': workspaceId.value,
      'task_id': taskId.value,
      'kind': _rustDraftKindNames[kind],
    },
  );
}
