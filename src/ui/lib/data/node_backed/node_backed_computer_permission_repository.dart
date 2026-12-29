import 'package:agent_orchestration/bridge/commands/computer_permission_commands.dart';
import 'package:agent_orchestration/bridge/node/node_command_channel.dart';
import 'package:agent_orchestration/data/models/computer_permission.dart';
import 'package:agent_orchestration/data/node_backed/node_command_execution.dart';
import 'package:agent_orchestration/data/repository/computer_permission_repository.dart';

final class NodeBackedComputerPermissionRepository
    implements ComputerPermissionRepository {
  const NodeBackedComputerPermissionRepository({required this.channel});

  final NodeCommandChannel channel;

  @override
  Future<bool> readIsAllowed(ComputerPermission permission) {
    return executeNodeCommand(
      channel,
      ComputerPermissionCommand(permission: permission),
    );
  }

  @override
  Future<void> choosePermission(
    ComputerPermission permission, {
    required bool isAllowed,
  }) {
    return executeNodeCommand(
      channel,
      ChooseComputerPermissionCommand(
        permission: permission,
        isAllowed: isAllowed,
      ),
    );
  }
}
