import 'dart:math';

import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';

void main() {
  test(
    'test_rule_detail_route_property_belongs_to_the_section_of_its_list',
    () {
      final Random random = seededRandom(5312001);

      for (int i = 0; i < propertyIterations; i += 1) {
        final RuleId ruleId = RuleId(randomText(random));
        final ProjectId projectId = ProjectId(randomText(random));

        final RuleDetailRoute fromAllRules = RuleDetailRoute(ruleId);
        final RuleDetailRoute fromProject = RuleDetailRoute.ofProject(
          ruleId,
          projectId,
        );

        expect(fromAllRules.listRoute, const SectionRoute(AppSection.rules));
        expect(fromAllRules.section, fromAllRules.listRoute.section);
        expect(fromProject.listRoute, ProjectRulesRoute(projectId));
        expect(fromProject.section, fromProject.listRoute.section);
      }
    },
  );

  test('test_identity_property_the_same_rule_of_another_list_is_another_'
      'page', () {
    final Random random = seededRandom(5312002);

    for (int i = 0; i < propertyIterations; i += 1) {
      final RuleId ruleId = RuleId(randomText(random));
      final ProjectId projectId = ProjectId('first-${randomText(random)}');
      final ProjectId otherProjectId = ProjectId(
        'second-${randomText(random)}',
      );
      final RuleDetailRoute ofProject = RuleDetailRoute.ofProject(
        ruleId,
        projectId,
      );

      expect(ofProject, RuleDetailRoute.ofProject(ruleId, projectId));
      expect(ofProject, isNot(RuleDetailRoute(ruleId)));
      expect(
        ofProject,
        isNot(RuleDetailRoute.ofProject(ruleId, otherProjectId)),
      );
    }
  });
}
