import 'package:agent_orchestration/shared/bridge/codecs/library_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/skill_content_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/workspace_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/commands/library_commands.dart'
    as node;
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/widgets/forms/switch_field.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import 'support/real_stack.dart';
import 'support/stack_navigation.dart';
import 'support/stack_node_commands.dart';
import 'support/stack_site_projects.dart';
import 'support/stack_waiting.dart';

const String _rulesTitle = 'Rules';
const String _noRulesTitle = 'No rules yet';
const String _skillsTitle = 'Skills';
const String _noSkillsTitle = 'No skills yet';
const String _ruleTitle = 'Keep commits small';
const String _ruleDetails = 'Small commits are easy to review.';
const String _changedRuleDetails = 'One change per commit.';
const String _skillName = 'release-notes';
const String _skillSummary = 'Write release notes';
const String _changedSkillSummary = 'Write notes for every release';
const String _skillInstructions = 'List merged pull requests.';
const String _changedSkillInstructions = 'Read the merged pull requests.';

node.SkillContent _buildSkillContent({
  required String summary,
  required String instructions,
}) {
  return node.SkillContent(
    skillName: _skillName,
    summary: summary,
    instructions: instructions,
    scope: const node.Scope(
      workspaces: node.AllWorkspaces(),
      projects: node.AllProjects(),
    ),
    usage: node.SkillUsage.whenChosen,
    improvement: node.SkillImprovement.never,
  );
}

Finder _findSwitch({required bool isOn}) {
  return find.byWidgetPredicate(
    (Widget widget) => widget is SwitchToggle && widget.value == isOn,
  );
}

void main() {
  final bool isStackMissing = findRealStackSkipReason() != null;

  testWidgets(
    'test_rules_screens_property_follow_the_rule_on_the_node',
    (WidgetTester tester) async {
      final StackWithProject opened = await openStackWithSiteProject(tester);
      final RealStack stack = opened.stack;
      final node.Scope siteScope = node.Scope(
        workspaces: node.OnlyWorkspaces(<WorkspaceId>[stack.homeWorkspaceId]),
        projects: node.OnlyProjects(<ProjectId>[opened.project.id]),
      );
      await openRailSection(
        tester,
        label: _rulesTitle,
        pageTitle: _rulesTitle,
      );
      await waitUntilShown(tester, find.text(_noRulesTitle));

      final node.Rule rule = await executeOnNode(
        tester,
        stack: stack,
        command: node.CreateRuleCommand(
          workspaceId: stack.homeWorkspaceId,
          title: _ruleTitle,
          details: _ruleDetails,
          scope: siteScope,
        ),
      );
      await waitUntilShown(tester, find.text(_ruleTitle));
      expect(find.text(_ruleDetails), findsOneWidget);
      expect(_findSwitch(isOn: true), findsOneWidget);

      await executeOnNode(
        tester,
        stack: stack,
        command: node.SetRuleEnabledCommand(ruleId: rule.id, enabled: false),
      );
      await waitUntilShown(tester, _findSwitch(isOn: false));

      await openSectionItem(
        tester,
        sectionTitle: _rulesTitle,
        itemTitle: _ruleTitle,
        pageTitle: _ruleTitle,
      );
      expect(find.text(_ruleDetails), findsOneWidget);
      await executeOnNode(
        tester,
        stack: stack,
        command: node.UpdateRuleCommand(
          workspaceId: stack.homeWorkspaceId,
          ruleId: rule.id,
          title: _ruleTitle,
          details: _changedRuleDetails,
          scope: siteScope,
        ),
      );
      await waitUntilShown(tester, find.text(_changedRuleDetails));
      expect(find.text(_ruleDetails), findsNothing);

      await executeOnNode(
        tester,
        stack: stack,
        command: node.DeleteRuleCommand(ruleId: rule.id),
      );
      await waitUntilShown(tester, find.text(_noRulesTitle));
      await waitUntilGone(tester, findPageTitle(_ruleTitle));
      await stack.close(tester);
    },
    skip: isStackMissing,
    timeout: realStackTimeout,
  );

  testWidgets(
    'test_skills_screens_property_follow_the_skill_on_the_node',
    (WidgetTester tester) async {
      final RealStack stack = await RealStack.openWithAccount(tester);
      await openRailSection(
        tester,
        label: _skillsTitle,
        pageTitle: _skillsTitle,
      );
      await waitUntilShown(tester, find.text(_noSkillsTitle));

      final node.Skill skill = await executeOnNode(
        tester,
        stack: stack,
        command: node.CreateSkillCommand(
          workspaceId: stack.homeWorkspaceId,
          content: _buildSkillContent(
            summary: _skillSummary,
            instructions: _skillInstructions,
          ),
        ),
      );
      await waitUntilShown(tester, find.text(_skillName));
      expect(find.text(_skillSummary), findsOneWidget);

      await openSectionItem(
        tester,
        sectionTitle: _skillsTitle,
        itemTitle: _skillName,
        pageTitle: _skillName,
      );
      expect(find.text(_skillInstructions), findsOneWidget);
      await executeOnNode(
        tester,
        stack: stack,
        command: node.UpdateSkillCommand(
          workspaceId: stack.homeWorkspaceId,
          skillId: skill.id,
          content: _buildSkillContent(
            summary: _changedSkillSummary,
            instructions: _changedSkillInstructions,
          ),
        ),
      );
      await waitUntilShown(tester, find.text(_changedSkillInstructions));
      expect(find.text(_skillInstructions), findsNothing);
      expect(find.text(_changedSkillSummary), findsOneWidget);

      await executeOnNode(
        tester,
        stack: stack,
        command: node.DeleteSkillCommand(skillId: skill.id),
      );
      await waitUntilShown(tester, find.text(_noSkillsTitle));
      await waitUntilGone(tester, findPageTitle(_skillName));
      await stack.close(tester);
    },
    skip: isStackMissing,
    timeout: realStackTimeout,
  );
}
