import 'package:agent_orchestration/shared/agon/agon_item.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/workspace_values.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';

import '../../../../support/agon_item_arguments.dart';

const List<AgonItemKind> scopedItemKinds = <AgonItemKind>[
  AgonItemKind.workflow,
  AgonItemKind.skill,
  AgonItemKind.rule,
];

JsonObject buildScopedItemFields({
  required AgonItemKind kind,
  required String title,
  required List<WorkspaceId> workspaceIds,
  required AppDependencies dependencies,
}) {
  final Scope scope = Scope(
    workspaces: OnlyWorkspaces(workspaceIds),
    projects: const AllProjects(),
  );
  return <String, Object?>{
    ...buildAgonItemArguments(
      kind: kind,
      title: title,
      dependencies: dependencies,
    ),
    if (kind == AgonItemKind.workflow)
      'availability': encodeWorkspaceScope(scope.workspaces)
    else
      'scope': encodeScope(scope),
  };
}
