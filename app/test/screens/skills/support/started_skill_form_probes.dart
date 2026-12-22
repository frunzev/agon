import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/library.dart';

import '../skill_form_probe.dart';

Future<SkillFormProbe> pumpSkillFormStartingFrom(
  WidgetTester tester,
  Random random,
  SkillDraft initialSkill,
) async {
  final SkillFormProbe probe = SkillFormProbe(
    initialSkill: initialSkill,
    otherSkills: const <Skill>[],
  );
  await pumpSkillFormProbe(tester, random, probe);
  return probe;
}
