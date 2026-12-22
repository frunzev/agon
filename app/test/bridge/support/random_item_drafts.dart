import 'dart:math';

import 'package:agent_orchestration/bridge/codecs/item_draft_values.dart';
import 'package:agent_orchestration/bridge/codecs/library_values.dart';
import 'package:agent_orchestration/bridge/codecs/schedule_values.dart';
import 'package:agent_orchestration/bridge/codecs/workspace_values.dart'
    show decodeScope;
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/library.dart'
    show RuleDraft, SkillDraft;

import '../../support/random_inputs.dart';
import 'hostile_texts.dart';
import 'random_catalog_json.dart';
import 'random_typed_values.dart';
import 'random_work_json.dart';

const List<DraftKind> workDraftKinds = <DraftKind>[
  DraftKind.task,
  DraftKind.job,
];

DraftedWork randomHostileDraftedWork(Random random) {
  final Schedule? schedule = random.nextBool()
      ? null
      : decodeSchedule(randomScheduleJson(random));

  final String title = randomHostileText(random);
  final String details = randomHostileText(random);
  final ProjectId? projectId = random.nextBool()
      ? null
      : randomProjectId(random);
  final RandomWorkSettings settings = randomWorkSettings(random);

  return DraftedWork(
    title: title,
    details: details,
    projectId: projectId,
    doer: settings.doer,
    runsOn: settings.runsOn,
    agentPlace: settings.agentPlace,
    skills: settings.skills,
    usesAutomaticSkills: settings.usesAutomaticSkills,
    approvalPolicy: settings.approvalPolicy,
    schedule: schedule,
  );
}

DraftedSkill randomHostileDraftedSkill(Random random) {
  final SkillDraft skill = SkillDraft(
    name: randomHostileText(random),
    summary: randomHostileText(random),
    instructions: randomHostileText(random),
    scope: decodeScope(randomScopeJson(random)),
    usage: pickOne(random, SkillUsage.values),
    improvement: pickOne(random, SkillImprovement.values),
  );
  return DraftedSkill(skill);
}

DraftedRule randomHostileDraftedRule(Random random) {
  final RuleDraft rule = RuleDraft(
    title: randomHostileText(random),
    details: randomHostileText(random),
    scope: decodeScope(randomScopeJson(random)),
  );
  return DraftedRule(rule);
}

DraftedItem randomHostileDraftedItem(Random random) {
  return pickOne(random, <DraftedItem>[
    randomHostileDraftedWork(random),
    randomHostileDraftedSkill(random),
    randomHostileDraftedRule(random),
  ]);
}

DraftKind pickKindOfDraftedItem(Random random, DraftedItem item) {
  return switch (item) {
    DraftedWork() => pickOne(random, workDraftKinds),
    DraftedSkill() => DraftKind.skill,
    DraftedRule() => DraftKind.rule,
  };
}
