import 'package:agent_orchestration/shared/bridge/node/node_command_channel.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/library.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';

import '../../../../support/rules/everywhere_scope.dart';
import 'identifier_ordered_records.dart';
import 'simulated_catalog_node.dart';
import 'simulated_node_replies.dart';
import 'simulated_scopes.dart';
import 'unloaded_workspace_repositories.dart';

typedef OpenedLibrary = ({
  NodeBackedWorkspaceRepository workspaces,
  NodeBackedSkillRepository skills,
  NodeBackedRuleRepository rules,
});

Future<OpenedLibrary> openLibrary(SimulatedCatalogNode simulated) async {
  final NodeCommandChannel channel = buildSimulatedChannel(
    IdentifierOrderedCatalogNode(simulated).answer,
  );
  final NodeBackedWorkspaceRepository workspaces =
      buildUnloadedWorkspaceRepository(channel);
  final NodeBackedSkillRepository skills = NodeBackedSkillRepository(
    channel: channel,
    workspaceRepository: workspaces,
  );
  final NodeBackedRuleRepository rules = NodeBackedRuleRepository(
    channel: channel,
    workspaceRepository: workspaces,
  );
  await workspaces.load();
  await skills.load();
  await rules.load();
  return (workspaces: workspaces, skills: skills, rules: rules);
}

void closeLibrary(OpenedLibrary opened) {
  opened.skills.dispose();
  opened.rules.dispose();
  opened.workspaces.dispose();
}

List<String> listNodeIds(
  List<Map<String, Object?>> records,
  WorkspaceId workspaceId,
) {
  final List<String> recordIds = <String>[
    for (final Map<String, Object?> record in records)
      if (isSimulatedScopeInWorkspace(record, workspaceId.value))
        record['id']! as String,
  ];
  recordIds.sort();
  return recordIds;
}

SkillDraft buildSkillDraft(String name) {
  return SkillDraft(
    name: name,
    summary: 'Summary',
    instructions: 'Instructions',
    scope: everywhereScope,
    usage: SkillUsage.automatic,
    improvement: SkillImprovement.never,
  );
}
