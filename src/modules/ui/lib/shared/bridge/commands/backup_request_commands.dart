import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/server_group_values.dart';
import 'package:agent_orchestration/shared/bridge/commands/node_command.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';

final class RequestServerBackupCommand implements NodeCommand<AppServersView> {
  const RequestServerBackupCommand({required this.deviceId});

  final DeviceId deviceId;

  @override
  String get name => 'request_server_backup';

  @override
  JsonObject get arguments => <String, Object?>{'device_id': deviceId.value};

  @override
  AppServersView decodeReply(Object? okValue) {
    return AppServersView.fromJson(okValue);
  }
}

final class WithdrawServerBackupCommand
    implements NodeCommand<AppServersView> {
  const WithdrawServerBackupCommand({required this.deviceId});

  final DeviceId deviceId;

  @override
  String get name => 'withdraw_server_backup';

  @override
  JsonObject get arguments => <String, Object?>{'device_id': deviceId.value};

  @override
  AppServersView decodeReply(Object? okValue) {
    return AppServersView.fromJson(okValue);
  }
}
