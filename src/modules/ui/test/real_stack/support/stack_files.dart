import 'package:agent_orchestration/shared/bridge/codecs/repository_file_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/commands/file_commands.dart'
    as node;

import 'real_stack.dart';
import 'runner_device.dart';
import 'stack_catalog.dart';

Future<node.AvailableRepositoryBranches?> findLocalRepositorySource(
  RealStack stack,
) async {
  final node.RepositoryBranchesView view = await stack.channel.execute(
    node.ListRepositoryBranchesCommand(
      projectId: findOnlyProjectId(stack),
      repositoryAddress: localRepositoryAddress,
      preferredRunnerId: null,
    ),
  );
  if (view is! node.AvailableRepositoryBranches) {
    return null;
  }
  return view;
}
