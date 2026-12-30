import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/bridge/commands/node_command.dart';
import 'package:agent_orchestration/shared/data/models/computer_permission.dart';

final class ComputerPermissionCommand implements NodeCommand<bool> {
  const ComputerPermissionCommand({required this.permission});

  final ComputerPermission permission;

  @override
  String get name => 'computer_permission';

  @override
  JsonObject get arguments => <String, Object?>{
    'permission': permission.wireName,
  };

  @override
  bool decodeReply(Object? okValue) => decodeFlag(okValue);
}

final class ChooseComputerPermissionCommand implements NodeCommand<void> {
  const ChooseComputerPermissionCommand({
    required this.permission,
    required this.isAllowed,
  });

  final ComputerPermission permission;
  final bool isAllowed;

  @override
  String get name => 'choose_computer_permission';

  @override
  JsonObject get arguments => <String, Object?>{
    'permission': permission.wireName,
    'allowed': isAllowed,
  };

  @override
  void decodeReply(Object? okValue) => decodeNothing(okValue);
}
