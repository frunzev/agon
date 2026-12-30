import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/library_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/skill_content_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/workspace_values.dart';
import 'package:agent_orchestration/shared/bridge/commands/library_commands.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';

import '../../../support/random_inputs.dart';
import '../support/hostile_texts.dart';
import '../support/node_wire_names.dart';
import '../support/random_catalog_json.dart';
import '../support/simple_command_properties.dart';
import 'support/command_reply_properties.dart';
import 'support/list_reply_properties.dart';
import 'support/modelled_command_properties.dart';
import 'support/single_field_commands.dart';

typedef _ModelledSkillContent = ({
  SkillContent content,
  List<Object?> givenFields,
  JsonObject expectedArguments,
});

const int _firstMemberSeed = 8610000;
const int _firstReplySeed = 8611000;
const int _firstListReplySeed = 8611500;
const int _nothingReplySeed = 8612000;

const List<String> _skillRequiredFields = <String>[
  'id',
  'name',
  'summary',
  'instructions',
  'scope',
  'usage',
  'source',
  'improvement',
];

const List<ModelledCommandRow> _skillCommandRows = <ModelledCommandRow>[
  ModelledCommandRow(
    typeName: 'list_skills_command',
    commandName: 'list_skills',
    build: _buildListSkills,
  ),
  ModelledCommandRow(
    typeName: 'create_skill_command',
    commandName: 'create_skill',
    build: _buildCreateSkill,
  ),
  ModelledCommandRow(
    typeName: 'update_skill_command',
    commandName: 'update_skill',
    build: _buildUpdateSkill,
  ),
  ModelledCommandRow(
    typeName: 'delete_skill_command',
    commandName: 'delete_skill',
    build: _buildDeleteSkill,
  ),
  ModelledCommandRow(
    typeName: 'undo_skill_change_command',
    commandName: 'undo_skill_change',
    build: _buildUndoSkillChange,
  ),
];

const List<ReplyRow> _skillReplyRows = <ReplyRow>[
  ReplyRow(
    typeName: 'create_skill_command',
    commandName: 'create_skill',
    buildObjectJson: randomSkillJson,
    requiredFields: _skillRequiredFields,
  ),
  ReplyRow(
    typeName: 'update_skill_command',
    commandName: 'update_skill',
    buildObjectJson: randomSkillJson,
    requiredFields: _skillRequiredFields,
  ),
  ReplyRow(
    typeName: 'undo_skill_change_command',
    commandName: 'undo_skill_change',
    buildObjectJson: randomSkillJson,
    requiredFields: _skillRequiredFields,
  ),
];

const List<ReplyRow> _skillListReplyRows = <ReplyRow>[
  ReplyRow(
    typeName: 'list_skills_command',
    commandName: 'list_skills',
    buildObjectJson: randomSkillJson,
    requiredFields: _skillRequiredFields,
  ),
];

void main() {
  testModelledCommandRows(_skillCommandRows, _firstMemberSeed);
  testObjectReplyRows(_skillReplyRows, _firstReplySeed);
  testListReplyRows(_skillListReplyRows, _firstListReplySeed);
  testNothingReplyProperties(
    typeName: 'delete_skill_command',
    seed: _nothingReplySeed,
    buildCommand: findCommandShape('delete_skill').buildCommand,
  );
}

_ModelledSkillContent _randomModelledSkillContent(Random random) {
  final String skillName = randomArgumentText(random);
  final String summary = randomHostileText(random);
  final String instructions = randomArgumentText(random);
  final JsonObject scopeJson = randomScopeJson(random);
  final String usageName = pickOne(random, nodeSkillUsages);
  final String improvementName = pickOne(random, nodeSkillImprovements);
  final Scope scope = decodeScope(scopeJson);
  final SkillUsage usage = SkillUsage.decode(usageName);
  final SkillImprovement improvement = SkillImprovement.decode(
    improvementName,
  );
  return (
    content: SkillContent(
      skillName: skillName,
      summary: summary,
      instructions: instructions,
      scope: scope,
      usage: usage,
      improvement: improvement,
    ),
    givenFields: <Object?>[
      skillName,
      summary,
      instructions,
      scope,
      usage,
      improvement,
    ],
    expectedArguments: <String, Object?>{
      'name': skillName,
      'summary': summary,
      'instructions': instructions,
      'scope': scopeJson,
      'usage': usageName,
      'improvement': improvementName,
    },
  );
}

List<Object?> _listContentFields(SkillContent content) {
  return <Object?>[
    content.skillName,
    content.summary,
    content.instructions,
    content.scope,
    content.usage,
    content.improvement,
  ];
}

ModelledCommand _buildListSkills(Random random) {
  final WorkspaceId workspaceId = WorkspaceId(randomHostileText(random));
  return modelSingleFieldCommand<ListSkillsCommand, WorkspaceId>(
    wireField: 'workspace_id',
    wireText: workspaceId.value,
    givenField: workspaceId,
    construct: (WorkspaceId workspaceId) =>
        ListSkillsCommand(workspaceId: workspaceId),
    readField: (ListSkillsCommand command) => command.workspaceId,
  );
}

ModelledCommand _buildCreateSkill(Random random) {
  final WorkspaceId workspaceId = WorkspaceId(randomHostileText(random));
  final _ModelledSkillContent skill = _randomModelledSkillContent(random);
  final CreateSkillCommand command = CreateSkillCommand(
    workspaceId: workspaceId,
    content: skill.content,
  );
  return (
    command: command,
    givenFields: <Object?>[workspaceId, ...skill.givenFields],
    keptFields: <Object?>[
      command.workspaceId,
      ..._listContentFields(command.content),
    ],
    expectedArguments: <String, Object?>{
      'workspace_id': workspaceId.value,
      ...skill.expectedArguments,
    },
  );
}

ModelledCommand _buildUpdateSkill(Random random) {
  final WorkspaceId workspaceId = WorkspaceId(randomHostileText(random));
  final SkillId skillId = SkillId(randomHostileText(random));
  final _ModelledSkillContent skill = _randomModelledSkillContent(random);
  final UpdateSkillCommand command = UpdateSkillCommand(
    workspaceId: workspaceId,
    skillId: skillId,
    content: skill.content,
  );
  return (
    command: command,
    givenFields: <Object?>[workspaceId, skillId, ...skill.givenFields],
    keptFields: <Object?>[
      command.workspaceId,
      command.skillId,
      ..._listContentFields(command.content),
    ],
    expectedArguments: <String, Object?>{
      'workspace_id': workspaceId.value,
      'skill_id': skillId.value,
      ...skill.expectedArguments,
    },
  );
}

ModelledCommand _buildDeleteSkill(Random random) {
  final SkillId skillId = SkillId(randomHostileText(random));
  return modelSingleFieldCommand<DeleteSkillCommand, SkillId>(
    wireField: 'skill_id',
    wireText: skillId.value,
    givenField: skillId,
    construct: (SkillId skillId) => DeleteSkillCommand(skillId: skillId),
    readField: (DeleteSkillCommand command) => command.skillId,
  );
}

ModelledCommand _buildUndoSkillChange(Random random) {
  final SkillId skillId = SkillId(randomHostileText(random));
  return modelSingleFieldCommand<UndoSkillChangeCommand, SkillId>(
    wireField: 'skill_id',
    wireText: skillId.value,
    givenField: skillId,
    construct: (SkillId skillId) => UndoSkillChangeCommand(skillId: skillId),
    readField: (UndoSkillChangeCommand command) => command.skillId,
  );
}
