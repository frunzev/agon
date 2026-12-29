import 'dart:async';

import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/library.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/shell/app_section.dart';

import '../support/forwarding_library_repositories.dart';

const SectionRoute skillsSectionRoute = SectionRoute(AppSection.skills);

final class HeldSkillRepository extends ForwardingSkillRepository {
  HeldSkillRepository({required super.stored});

  Completer<void>? heldSave;
  Completer<void>? heldUndo;
  int saveCount = 0;
  int undoCount = 0;

  @override
  Future<Skill> createSkill(SkillDraft draft) async {
    await _waitForRelease();
    return await stored.createSkill(draft);
  }

  @override
  Future<Skill> updateSkill(SkillId skillId, SkillDraft draft) async {
    await _waitForRelease();
    return await stored.updateSkill(skillId, draft);
  }

  @override
  Future<Skill> undoLatestAgentChange(SkillId skillId) async {
    undoCount += 1;
    final Completer<void>? hold = heldUndo;
    if (hold != null) {
      await hold.future;
    }
    return await stored.undoLatestAgentChange(skillId);
  }

  Future<void> _waitForRelease() async {
    saveCount += 1;
    final Completer<void>? hold = heldSave;
    if (hold != null) {
      await hold.future;
    }
  }
}
