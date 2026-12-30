import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/library.dart';
import 'package:flutter/foundation.dart';

abstract interface class SkillRepository implements Listenable {
  List<Skill> listSkills();

  Skill findSkill(SkillId skillId);

  Future<Skill> createSkill(SkillDraft draft);

  Future<Skill> updateSkill(SkillId skillId, SkillDraft draft);

  Future<void> deleteSkill(SkillId skillId);

  Future<Skill> undoLatestAgentChange(SkillId skillId);
}
