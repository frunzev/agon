import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/change_values.dart'
    as node;
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/library.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:agent_orchestration/shared/data/repository/record_not_found.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/people_facing_refusal_matchers.dart';
import '../../../support/random_inputs.dart';
import 'support/home_libraries.dart';
import 'support/opened_node_library.dart';
import 'support/simulated_catalog_node.dart';
import 'support/simulated_scopes.dart';

const int _pumpCount = 50;

void main() {
  test('test_create_skill_property_names_stay_unique', () async {
    final Random random = seededRandom(9801);
    final HomeLibrary home = await openHomeLibrary();
    final OpenedLibrary opened = home.opened;

    for (int i = 0; i < propertyIterations; i += 1) {
      final String name = pickOne(random, <String>[
        'review-${random.nextInt(30)}',
        'Bad Name',
        '',
      ]);
      final bool isTaken = opened.skills.listSkills().any(
        (Skill skill) => skill.name == name,
      );
      final Future<Skill> creating = opened.skills.createSkill(
        buildSkillDraft(name),
      );
      if (name == 'Bad Name' || name.isEmpty) {
        await expectLater(creating, throwsPeopleFacingRefusal);
      } else if (isTaken) {
        await expectLater(creating, throwsStateError);
      } else {
        final Skill skill = await creating;
        expect(opened.skills.findSkill(skill.id).source, SkillSource.created);
      }
      final List<Skill> skills = opened.skills.listSkills();
      expect(
        skills.map((Skill skill) => skill.name).toSet().length,
        skills.length,
      );
      expect(<String>[
        for (final Skill skill in skills) skill.id.value,
      ], listNodeIds(home.simulated.skills, home.workspaceId));
    }
    expect(
      () => opened.skills.findSkill(const SkillId('missing')),
      throwsA(isA<RecordNotFound>()),
    );
    closeLibrary(opened);
  });

  test('test_apply_change_property_reloads_only_on_library_topics', () async {
    final Random random = seededRandom(9802);
    final HomeLibrary home = await openHomeLibrary();
    final OpenedLibrary opened = home.opened;

    for (int i = 0; i < propertyIterations; i += 1) {
      final int skillCount = opened.skills.listSkills().length;
      final int ruleCount = opened.rules.listRules().length;
      home.simulated.addSkill(
        workspaceId: home.workspaceId.value,
        name: 'remote-$i',
      );
      home.simulated.addRule(
        workspaceId: home.workspaceId.value,
        title: 'Rule $i',
      );
      final node.ChangeArea area = pickOne(random, node.ChangeArea.values);
      await opened.skills.applyChange(node.AreaChanged(area: area));
      await opened.rules.applyChange(node.AreaChanged(area: area));
      expect(
        opened.skills.listSkills().length,
        area == node.ChangeArea.skills
            ? listNodeIds(home.simulated.skills, home.workspaceId).length
            : skillCount,
      );
      expect(
        opened.rules.listRules().length,
        area == node.ChangeArea.rules
            ? listNodeIds(home.simulated.rules, home.workspaceId).length
            : ruleCount,
      );
    }
    closeLibrary(opened);
  });

  test('test_list_skills_property_follows_current_workspace', () async {
    final Random random = seededRandom(9803);
    final SimulatedCatalogNode simulated = SimulatedCatalogNode(
      hasAccount: true,
    );
    for (final String name in <String>['home', 'office', 'lab']) {
      final String workspaceId = simulated.addWorkspace(name)['id']! as String;
      simulated.addSkill(workspaceId: workspaceId, name: '$name-skill');
      final Map<String, Object?> rule = simulated.addRule(
        workspaceId: workspaceId,
        title: '$name rule',
      );
      rule['scope'] = buildSimulatedScopeOnlyIn(workspaceId);
    }
    final OpenedLibrary opened = await openLibrary(simulated);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Workspace chosen = pickOne(
        random,
        opened.workspaces.listWorkspaces(),
      );
      await opened.workspaces.switchWorkspace(chosen.id);
      await pumpEventQueue(times: _pumpCount);
      expect(
        <String>[
          for (final Skill skill in opened.skills.listSkills()) skill.name,
        ],
        <String>['${chosen.name}-skill'],
      );
      expect(
        <String>[for (final Rule rule in opened.rules.listRules()) rule.title],
        <String>['${chosen.name} rule'],
      );
    }
    closeLibrary(opened);
  });
}
