import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/workspace_values.dart'
    show encodeScope;
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/library.dart';
import 'package:agent_orchestration/shared/data/models/scope.dart';

import '../../../../support/gallery/gallery_identifiers.dart';
import '../../../../support/random_inputs.dart';
import '../../../../support/sample_scopes.dart';

const WorkspaceId ruleWorkspaceId = GalleryWorkspaceIds.acme;

Scope randomScopeInRuleWorkspace(Random random) {
  final Scope scope = randomScope(random);
  final WorkspaceScope workspaces = scope.workspaces;
  if (workspaces is! OnlyWorkspaces) {
    return scope;
  }
  if (workspaces.workspaces.contains(ruleWorkspaceId)) {
    return scope;
  }

  final List<WorkspaceId> widened = <WorkspaceId>[
    ...workspaces.workspaces,
    ruleWorkspaceId,
  ];
  return Scope(workspaces: OnlyWorkspaces(widened), projects: scope.projects);
}

RuleDraft randomRuleDraft(Random random) {
  return RuleDraft(
    title: 'Keep ${randomWordPhrase(random)}',
    details: randomText(random),
    scope: randomScopeInRuleWorkspace(random),
  );
}

RuleId randomMissingRuleId(Random random) {
  return RuleId('rule-missing-${randomText(random)}');
}

String describeScope(Scope scope) {
  return encodeScope(scope).toString();
}

String describeRuleContent(Rule rule) {
  return '${rule.title} ${rule.details} ${rule.enabled} '
      '${describeScope(rule.scope)}';
}
