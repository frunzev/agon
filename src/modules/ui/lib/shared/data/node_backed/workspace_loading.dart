import 'package:agent_orchestration/shared/bridge/codecs/account_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/catalog_views.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/commands/device_commands.dart';
import 'package:agent_orchestration/shared/bridge/node/node_command_channel.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';
import 'package:agent_orchestration/shared/data/node_backed/mapping.dart';

Future<List<Workspace>> loadWorkspacesFromNode({
  required NodeCommandChannel channel,
  required node.StatusView status,
}) async {
  if (status.account == null) {
    return const <Workspace>[];
  }

  final List<node.WorkspaceView> views = await executeNodeCommand(
    channel,
    const ListWorkspacesCommand(),
  );
  return List<Workspace>.unmodifiable(<Workspace>[
    for (final node.WorkspaceView view in views)
      mapWorkspaceFromNode(view.workspace),
  ]);
}
