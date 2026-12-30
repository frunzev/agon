import 'dart:math';

import 'package:agent_orchestration/shared/data/models/library.dart';

import 'catalog_repository_rigs.dart';
import 'random_workspace_switches.dart';
import 'simulated_scopes.dart';

List<String> listNodeRuleIdsHere(RuleRig rig) {
  final String currentWorkspaceId = rig.workspaces.currentWorkspace().id.value;
  return <String>[
    for (final Map<String, Object?> rule in rig.node.simulated.rules)
      if (isSimulatedScopeInWorkspace(rule, currentWorkspaceId))
        rule['id']! as String,
  ];
}

List<String> listShownRuleIds(RuleRig rig) {
  return <String>[
    for (final Rule rule in rig.rules.listRules()) rule.id.value,
  ];
}

Future<RuleRig> openRuleRigInRandomWorkspace(Random random) async {
  final RuleRig rig = await openRuleRig(random);
  await switchToRandomWorkspace(
    random,
    workspaces: rig.workspaces,
    workspaceIds: rig.workspaceIds,
  );
  return rig;
}
