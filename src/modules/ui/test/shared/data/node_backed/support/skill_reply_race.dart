import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/change_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/workspace_values.dart'
    show encodeScope;
import 'package:agent_orchestration/shared/bridge/node/node_command_channel.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/library.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';

import '../../../../support/random_inputs.dart';
import '../../fakes/support/rule_inputs.dart';
import '../../fakes/support/skill_inputs.dart';
import '../../fakes/support/workspace_scope_inputs.dart';
import 'announced_race_channels.dart';
import 'identifier_ordered_records.dart';
import 'other_workspace_picks.dart';
import 'out_of_order_replies.dart';
import 'reply_race_properties.dart';
import 'simulated_catalog_node.dart';
import 'simulated_node_replies.dart';
import 'simulated_workspace_nodes.dart';

const List<String> _workspaceNames = <String>['home', 'lab', 'studio'];
const int _largestSeededSkillCount = 6;
const String _skillKind = 'skill';
const String _agentRunOrigin = 'approved_agent_run';
const Set<String> _skillChangeCommands = <String>{
  'create_skill',
  'update_skill',
  'undo_skill_change',
  'delete_skill',
};
const node.AreaChanged _skillsChanged = node.AreaChanged(
  area: node.ChangeArea.skills,
);

final class SkillReplyRace implements ReplyRace {
  SkillReplyRace._({
    required this.node,
    required this.transport,
    required this.announcements,
    required this.workspaces,
    required this.skills,
    required this.workspaceIds,
    required NodeCommandChannel reloadChannel,
  }) : _reloadChannel = reloadChannel;

  final SimulatedCatalogNode node;
  @override
  final OutOfOrderReplyTransport transport;
  final AnnouncingNodeAnswer announcements;
  final NodeBackedWorkspaceRepository workspaces;
  final NodeBackedSkillRepository skills;
  final List<WorkspaceId> workspaceIds;
  final NodeCommandChannel _reloadChannel;
  @override
  final PendingRaceWork pendingWork = PendingRaceWork();

  void announceSkillChange() {
    pendingWork.start(skills.applyChange(_skillsChanged));
  }

  @override
  void deliverWaitingAnnouncement() {
    if (announcements.waitingAnnouncements == 0) {
      return;
    }
    announcements.takeAnnouncement();
    announceSkillChange();
  }

  Future<void> _releaseEverything() {
    return releaseRepliesAndAnnouncements(
      transport: transport,
      announcements: announcements,
      deliverAnnouncement: announceSkillChange,
    );
  }

  @override
  Future<void> settle() async {
    await _releaseEverything();
    await pendingWork.finish();
    await _releaseEverything();
  }

  @override
  List<String> describeShown() => _describeSkills(skills.listSkills());

  @override
  List<String> listShownIdentifiers() {
    return <String>[
      for (final Skill skill in skills.listSkills()) skill.id.value,
    ];
  }

  @override
  Future<List<String>> describeReload() async {
    final NodeBackedSkillRepository reloaded = NodeBackedSkillRepository(
      channel: _reloadChannel,
      workspaceRepository: workspaces,
    );
    await reloaded.load();
    final List<String> listing = _describeSkills(reloaded.listSkills());
    reloaded.dispose();
    return listing;
  }

  @override
  void close() {
    skills.dispose();
    workspaces.dispose();
  }
}

List<String> _describeSkills(List<Skill> skills) {
  return <String>[
    for (final Skill skill in skills)
      '${describeSkill(skill)} ${describeScope(skill.scope)}',
  ];
}

Map<String, Object?> _randomAgentChangeJson(Random random) {
  return <String, Object?>{
    'origin': <String, Object?>{
      'kind': _agentRunOrigin,
      'run_id': 'run-${random.nextInt(1000)}',
    },
    'saved_at': '2026-10-20T09:00:00.000Z',
    'replaced_instructions': randomText(random),
  };
}

void _addSkillTo(
  Random random,
  SimulatedCatalogNode simulated,
  List<WorkspaceId> workspaceIds,
) {
  final Map<String, Object?> skill = simulated.addSkill(
    workspaceId: pickOne(random, workspaceIds).value,
    name: simulated.nextIdentifier('elsewhere'),
  );
  skill['id'] = randomRecordIdentifier(random, _skillKind);
  skill['scope'] = encodeScope(randomScopeOver(random, workspaceIds));
  skill['history'] = <Object?>[
    if (random.nextBool()) _randomAgentChangeJson(random),
  ];
}

Future<SkillReplyRace> openSkillReplyRace(Random random) async {
  final SimulatedWorkspaceNode seeded = buildSimulatedWorkspaceNode(
    _workspaceNames,
  );
  final int seededCount = random.nextInt(_largestSeededSkillCount);
  for (int i = 0; i < seededCount; i += 1) {
    _addSkillTo(random, seeded.node, seeded.workspaceIds);
  }
  final IdentifierOrderedCatalogNode ordered = IdentifierOrderedCatalogNode(
    seeded.node,
  );
  final AnnouncedRaceChannel raced = await openAnnouncedRaceChannel(
    answer: ordered.answer,
    changeCommands: _skillChangeCommands,
    random: random,
  );
  final NodeBackedSkillRepository skills = NodeBackedSkillRepository(
    channel: raced.channel,
    workspaceRepository: raced.workspaces,
  );
  await skills.load();
  raced.transport.isHoldingReplies = true;
  return SkillReplyRace._(
    node: seeded.node,
    transport: raced.transport,
    announcements: raced.announcements,
    workspaces: raced.workspaces,
    skills: skills,
    workspaceIds: seeded.workspaceIds,
    reloadChannel: buildSimulatedChannel(ordered.answer),
  );
}

SkillDraft _randomRaceSkillDraft(Random random, SkillReplyRace race) {
  final SkillDraft named = randomSkillDraftNamed(
    random,
    race.node.nextIdentifier('made'),
  );
  return SkillDraft(
    name: named.name,
    summary: named.summary,
    instructions: named.instructions,
    scope: randomScopeOver(random, race.workspaceIds),
    usage: named.usage,
    improvement: named.improvement,
  );
}

SkillId? _pickListedSkillId(Random random, SkillReplyRace race) {
  final List<Skill> listed = race.skills.listSkills();
  if (listed.isEmpty) {
    return null;
  }
  return pickOne(random, listed).id;
}

void createRaceSkill(Random random, SkillReplyRace race) {
  final SkillDraft draft = _randomRaceSkillDraft(random, race);
  race.pendingWork.start(race.skills.createSkill(draft));
}

void updateRaceSkill(Random random, SkillReplyRace race) {
  final SkillId? skillId = _pickListedSkillId(random, race);
  if (skillId == null) {
    return;
  }
  final SkillDraft draft = _randomRaceSkillDraft(random, race);
  race.pendingWork.start(race.skills.updateSkill(skillId, draft));
}

void undoRaceSkillChange(Random random, SkillReplyRace race) {
  final SkillId? skillId = _pickListedSkillId(random, race);
  if (skillId == null) {
    return;
  }
  race.pendingWork.start(race.skills.undoLatestAgentChange(skillId));
}

void deleteRaceSkill(Random random, SkillReplyRace race) {
  final SkillId? skillId = _pickListedSkillId(random, race);
  if (skillId == null) {
    return;
  }
  race.pendingWork.start(race.skills.deleteSkill(skillId));
}

void switchSkillRaceWorkspace(Random random, SkillReplyRace race) {
  final WorkspaceId otherWorkspaceId = pickAnotherWorkspaceId(
    random,
    race.workspaces,
  );
  race.pendingWork.start(race.workspaces.switchWorkspace(otherWorkspaceId));
}

void addSkillElsewhere(Random random, SkillReplyRace race) {
  _addSkillTo(random, race.node, race.workspaceIds);
  race.announceSkillChange();
}

void editSkillElsewhere(Random random, SkillReplyRace race) {
  if (race.node.skills.isEmpty) {
    return;
  }
  final Map<String, Object?> skill = pickOne(random, race.node.skills);
  skill['summary'] = randomText(random);
  skill['scope'] = encodeScope(randomScopeOver(random, race.workspaceIds));
  skill['history'] = <Object?>[
    ...skill['history']! as List<Object?>,
    _randomAgentChangeJson(random),
  ];
  race.announceSkillChange();
}

void deleteSkillElsewhere(Random random, SkillReplyRace race) {
  if (race.node.skills.isEmpty) {
    return;
  }
  race.node.skills.remove(pickOne(random, race.node.skills));
  race.announceSkillChange();
}
