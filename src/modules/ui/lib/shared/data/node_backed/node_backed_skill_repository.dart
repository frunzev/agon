import 'package:agent_orchestration/shared/bridge/codecs/change_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/library_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/commands/library_commands.dart';
import 'package:agent_orchestration/shared/bridge/node/node_command_channel.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/library.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';
import 'package:agent_orchestration/shared/data/node_backed/mapping/skill_content_mapping.dart';
import 'package:agent_orchestration/shared/data/node_backed/workspace_listing.dart';
import 'package:agent_orchestration/shared/data/repository/skill_repository.dart';
import 'package:agent_orchestration/shared/data/repository/workspace_repository.dart';
import 'package:agent_orchestration/shared/data/rules/record_lists.dart';
import 'package:agent_orchestration/shared/data/rules/skill_records.dart';
import 'package:flutter/foundation.dart';

const Set<node.ChangeArea> _skillAreas = <node.ChangeArea>{
  node.ChangeArea.skills,
};

final class NodeBackedSkillRepository extends ChangeNotifier
    implements SkillRepository, NodeSynchronized {
  NodeBackedSkillRepository({
    required NodeCommandChannel channel,
    required WorkspaceRepository workspaceRepository,
  }) : _channel = channel,
       _workspaceRepository = workspaceRepository {
    _workspaceRepository.addListener(_loadAfterWorkspaceChange);
  }

  final NodeCommandChannel _channel;
  final WorkspaceRepository _workspaceRepository;
  final FetchSequence _fetches = FetchSequence();
  List<Skill> _skills = const <Skill>[];

  @override
  Future<void> load() async {
    final int fetch = _fetches.startFetch();
    final List<Skill> skills = await _loadSkills();
    if (!_fetches.acceptIfNewest(fetch)) {
      if (_fetches.isLatestFetch(fetch)) {
        await load();
      }
      return;
    }

    _skills = skills;
    notifyListeners();
  }

  @override
  Future<void> applyChange(node.ChangeTopic topic) async {
    if (isChangeInAreas(topic, _skillAreas)) {
      await load();
    }
  }

  @override
  List<Skill> listSkills() => _skills;

  @override
  Skill findSkill(SkillId skillId) {
    return findSkillById(_skills, skillId);
  }

  @override
  Future<Skill> createSkill(SkillDraft draft) async {
    requireCreatableSkillName(name: draft.name, existingSkills: _skills);

    final int change = _fetches.startLocalChange();
    final node.Skill created = await executeNodeCommand(
      _channel,
      CreateSkillCommand(
        workspaceId: _workspaceRepository.currentWorkspace().id,
        content: mapSkillDraftToNode(draft),
      ),
    );
    return _storeSkill(created, change);
  }

  @override
  Future<Skill> updateSkill(SkillId skillId, SkillDraft draft) async {
    requireUpdatableSkill(skillId: skillId, name: draft.name, skills: _skills);

    final int change = _fetches.startLocalChange();
    final node.Skill updated = await executeNodeCommand(
      _channel,
      UpdateSkillCommand(
        workspaceId: _workspaceRepository.currentWorkspace().id,
        skillId: skillId,
        content: mapSkillDraftToNode(draft),
      ),
    );
    return _storeSkill(updated, change);
  }

  @override
  Future<Skill> undoLatestAgentChange(SkillId skillId) async {
    findSkill(skillId);
    final int change = _fetches.startLocalChange();
    final node.Skill restored = await executeNodeCommand(
      _channel,
      UndoSkillChangeCommand(skillId: skillId),
    );
    return _storeSkill(restored, change);
  }

  @override
  Future<void> deleteSkill(SkillId skillId) async {
    findSkill(skillId);
    final int change = _fetches.startLocalChange();
    await executeNodeCommand(_channel, DeleteSkillCommand(skillId: skillId));

    _fetches.finishLocalChange(change, reloadWhenOvertaken: load);
    _skills = removeRecord(
      _skills,
      matches: (Skill skill) => skill.id == skillId,
    );
    notifyListeners();
  }

  @override
  void dispose() {
    _workspaceRepository.removeListener(_loadAfterWorkspaceChange);
    super.dispose();
  }

  void _loadAfterWorkspaceChange() {
    startBackgroundNodeWork(load);
  }

  Skill _storeSkill(Skill skill, int change) {
    _fetches.finishLocalChange(change, reloadWhenOvertaken: load);
    _skills = placeInWorkspaceListing(
      _skills,
      record: skill,
      recordWorkspaces: skill.scope.workspaces,
      listedWorkspaceId: _workspaceRepository.currentWorkspace().id,
      identify: (Skill listed) => listed.id.value,
    );
    notifyListeners();
    return skill;
  }

  Future<List<Skill>> _loadSkills() async {
    final WorkspaceId? workspaceId = findCurrentWorkspaceId(
      _workspaceRepository,
    );
    if (workspaceId == null) {
      return const <Skill>[];
    }

    final List<node.Skill> skills = await executeNodeCommand(
      _channel,
      ListSkillsCommand(workspaceId: workspaceId),
    );
    return List<Skill>.unmodifiable(<Skill>[
      for (final node.Skill skill in skills) skill,
    ]);
  }
}
