import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/library.dart';
import 'package:agent_orchestration/shared/data/repository/record_not_found.dart';
import 'package:agent_orchestration/shared/data/rules/record_lists.dart';
import 'package:agent_orchestration/shared/data/rules/skill_names.dart';

const String _skillKind = 'skill';

Skill findSkillById(List<Skill> skills, SkillId skillId) {
  return findRecord(
    skills,
    matches: (Skill skill) => skill.id == skillId,
    kind: _skillKind,
    identifier: skillId.value,
  );
}

void requireCreatableSkillName({
  required String name,
  required List<Skill> existingSkills,
}) {
  requireValidSkillName(name);
  requireFreeSkillName(name: name, otherSkills: existingSkills);
}

Skill requireUpdatableSkill({
  required SkillId skillId,
  required String name,
  required List<Skill> skills,
}) {
  requireValidSkillName(name);
  final Skill original = findSkillById(skills, skillId);
  final List<Skill> otherSkills = removeRecord(
    skills,
    matches: (Skill skill) => skill.id == skillId,
  );
  requireFreeSkillName(name: name, otherSkills: otherSkills);

  return original;
}
