import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/library_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/skill_content_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/workspace_values.dart';

import '../../../support/random_inputs.dart';
import 'random_catalog_json.dart';

SkillContent randomSkillContent(Random random) {
  return SkillContent(
    skillName: randomText(random),
    summary: randomText(random),
    instructions: randomText(random),
    scope: decodeScope(randomScopeJson(random)),
    usage: pickOne(random, SkillUsage.values),
    improvement: pickOne(random, SkillImprovement.values),
  );
}
