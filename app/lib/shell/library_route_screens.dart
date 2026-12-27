import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/screens/rules.dart';
import 'package:agent_orchestration/screens/skills/skill_detail_screen.dart';
import 'package:agent_orchestration/screens/skills/skills_screen.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';

Widget buildSkillsScreen({
  required AppDependencies dependencies,
  required AppNavigation navigation,
}) {
  return SkillsScreen(
    skillRepository: dependencies.skillRepository,
    workflowRepository: dependencies.workflowRepository,
    jobRepository: dependencies.jobRepository,
    taskRepository: dependencies.taskRepository,
    workspaceRepository: dependencies.workspaceRepository,
    projectRepository: dependencies.projectRepository,
    navigation: navigation,
  );
}

Widget buildSkillDetailScreen({
  required SkillDetailRoute route,
  required AppDependencies dependencies,
  required AppNavigation navigation,
}) {
  return SkillDetailScreen(
    skillId: route.skillId,
    skillRepository: dependencies.skillRepository,
    workflowRepository: dependencies.workflowRepository,
    jobRepository: dependencies.jobRepository,
    taskRepository: dependencies.taskRepository,
    workspaceRepository: dependencies.workspaceRepository,
    projectRepository: dependencies.projectRepository,
    clock: dependencies.clock,
    navigation: navigation,
  );
}

Widget buildRulesScreen({
  required AppDependencies dependencies,
  required AppNavigation navigation,
}) {
  return RulesScreen(
    ruleRepository: dependencies.ruleRepository,
    workspaceRepository: dependencies.workspaceRepository,
    projectRepository: dependencies.projectRepository,
    navigation: navigation,
  );
}

Widget buildRuleDetailScreen({
  required RuleDetailRoute route,
  required AppDependencies dependencies,
  required AppNavigation navigation,
}) {
  return RuleDetailScreen(
    ruleId: route.ruleId,
    listRoute: route.listRoute,
    ruleRepository: dependencies.ruleRepository,
    workspaceRepository: dependencies.workspaceRepository,
    projectRepository: dependencies.projectRepository,
    navigation: navigation,
  );
}
