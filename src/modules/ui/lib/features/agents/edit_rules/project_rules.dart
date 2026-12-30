import 'package:agent_orchestration/shared/data/models/library.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/data/models/scope.dart';
import 'package:agent_orchestration/shared/data/rules/scope_rules.dart';
import 'package:agent_orchestration/shared/presentation/count_text.dart';
import 'package:agent_orchestration/shared/presentation/scope_catalog.dart';

const String _countSeparator = ', ';
const String _noRulesYet = 'None yet';

enum RuleReach { oneProject, severalProjects, allProjects }

List<Rule> findProjectRules(List<Rule> rules, Project project) {
  return <Rule>[
    for (final Rule rule in rules)
      if (doesScopeApply(
        scope: rule.scope,
        workspaceId: project.workspaceId,
        projectId: project.id,
      ))
        rule,
  ];
}

RuleReach findRuleReach(Rule rule, ScopeCatalog catalog) {
  final ProjectScope projects = catalog.keepKnownPlaces(rule.scope).projects;
  return switch (projects) {
    AllProjects() => RuleReach.allProjects,
    OnlyProjects() when projects.projects.length > 1 =>
      RuleReach.severalProjects,
    OnlyProjects() => RuleReach.oneProject,
  };
}

String describeRuleCounts(List<Rule> rules) {
  if (rules.isEmpty) {
    return _noRulesYet;
  }

  final int enabledCount = rules.where(_isEnabled).length;
  final int disabledCount = rules.length - enabledCount;
  return <String>[
    if (enabledCount > 0) '$enabledCount on',
    if (disabledCount > 0) '$disabledCount off',
  ].join(_countSeparator);
}

String offerUnusedRules(int unusedCount) {
  final String unusedRules = describeCount(
    unusedCount,
    singular: 'rule that is off',
    plural: 'rules that are off',
  );
  return 'Show $unusedRules';
}

bool _isEnabled(Rule rule) => rule.enabled;
