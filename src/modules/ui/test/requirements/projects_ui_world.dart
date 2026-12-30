import 'package:agent_orchestration/features/agents/edit_rules/project_rules_screen.dart';
import 'package:agent_orchestration/shared/agon/agon_item.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/library.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/data/models/scope.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import '../support/form_finders.dart';
import '../support/list_harness.dart';
import 'main_agent_ui_world.dart';

final class ProjectsUiWorld {
  ProjectsUiWorld({required WidgetTester tester})
    : app = MainAgentUiWorld(tester: tester) {
    app.replaceDependencies(buildDependenciesWithRules(const <Rule>[]));
  }

  final MainAgentUiWorld app;
  final Map<String, ProjectId> _projects = <String, ProjectId>{};

  WidgetTester get tester => app.tester;

  Future<ProjectId> findOrAddProject(String name) async {
    final ProjectId? known = _projects[name];
    if (known != null) {
      return known;
    }
    final AgonItem item = await app.saveItem(AgonItemKind.project, name);
    final ProjectId projectId = ProjectId(item.id);
    _projects[name] = projectId;
    return projectId;
  }

  Future<Project> findProject(String name) async {
    return app.dependencies.projectRepository.findProject(
      await findOrAddProject(name),
    );
  }

  Future<Rule> addRule(String title, ProjectScope projects) {
    return app.dependencies.ruleRepository.createRule(
      RuleDraft(
        title: title,
        details: 'Written for the scenario',
        scope: Scope(workspaces: const AllWorkspaces(), projects: projects),
      ),
    );
  }

  Future<Rule> addRuleOnlyFor(String title, String projectName) async {
    final ProjectId projectId = await findOrAddProject(projectName);
    return await addRule(title, OnlyProjects(<ProjectId>[projectId]));
  }

  Future<void> addUnusedRuleFor(String title, String projectName) async {
    final Rule rule = await addRuleOnlyFor(title, projectName);
    await app.dependencies.ruleRepository.turnRuleOff(rule.id);
  }

  Rule findRule(String title) {
    return app.dependencies.ruleRepository.listRules().singleWhere(
      (Rule rule) => rule.title == title,
    );
  }

  Future<void> openProject(String name) async {
    await app.openApp(ProjectRoute(await findOrAddProject(name)));
  }

  Future<void> openRules(String projectName) async {
    await openProject(projectName);
    await tapVisible(tester, find.text('Rules').last);
    await pumpFrames(tester);
  }

  Finder findRulesPage() => find.byType(ProjectRulesScreen);
}
