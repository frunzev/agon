import 'package:agent_orchestration/shared/bridge/codecs/identifier_codecs.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/data/models/app_server_group.dart'
    show ServerStanding, ThisDeviceStanding;
import 'package:agent_orchestration/shared/data/models/identifiers.dart';

export 'package:agent_orchestration/shared/data/models/app_server_group.dart'
    show ServerStanding, ThisDeviceStanding;

final class BackupCopyView implements JsonEncodable {
  const BackupCopyView({
    required this.changesBehind,
    required this.verifiedAt,
  });

  factory BackupCopyView.fromJson(Object? json) {
    final JsonObject fields = decodeObject(json);
    return BackupCopyView(
      changesBehind: readField(fields, 'changes_behind', decodeCount),
      verifiedAt: readField(fields, 'verified_at', decodeMoment),
    );
  }

  final int changesBehind;
  final DateTime verifiedAt;

  @override
  JsonObject toJson() {
    return <String, Object?>{
      'changes_behind': changesBehind,
      'verified_at': encodeMoment(verifiedAt),
    };
  }
}

final class AppServerView implements JsonEncodable {
  const AppServerView({
    required this.deviceId,
    required this.standing,
    required this.copy,
  });

  factory AppServerView.fromJson(Object? json) {
    final JsonObject fields = decodeObject(json);
    return AppServerView(
      deviceId: readField(fields, 'device_id', decodeDeviceId),
      standing: readField(fields, 'standing', ServerStanding.decode),
      copy: readOptionalField(fields, 'copy', BackupCopyView.fromJson),
    );
  }

  final DeviceId deviceId;
  final ServerStanding standing;
  final BackupCopyView? copy;

  @override
  JsonObject toJson() {
    return <String, Object?>{
      'device_id': deviceId.value,
      'standing': standing.wireName,
      'copy': copy?.toJson(),
    };
  }
}

final class AppServersView implements JsonEncodable {
  AppServersView({
    required List<AppServerView> servers,
    required this.thisDevice,
    required this.canKeepBackup,
    List<DeviceId> requestedBackups = const <DeviceId>[],
  }) : servers = List<AppServerView>.unmodifiable(servers),
       requestedBackups = List<DeviceId>.unmodifiable(requestedBackups);

  factory AppServersView.fromJson(Object? json) {
    final JsonObject fields = decodeObject(json);
    return AppServersView(
      servers: readListField(fields, 'servers', AppServerView.fromJson),
      thisDevice: readField(fields, 'this_device', ThisDeviceStanding.decode),
      canKeepBackup: readField(fields, 'can_keep_backup', decodeFlag),
      requestedBackups: readListFieldWhenPresent(
        fields,
        'requested_backups',
        decodeDeviceId,
      ),
    );
  }

  final List<AppServerView> servers;
  final ThisDeviceStanding thisDevice;
  final bool canKeepBackup;
  final List<DeviceId> requestedBackups;

  @override
  JsonObject toJson() {
    return <String, Object?>{
      'servers': encodeList(servers),
      'this_device': thisDevice.wireName,
      'can_keep_backup': canKeepBackup,
      'requested_backups': <String>[
        for (final DeviceId deviceId in requestedBackups) deviceId.value,
      ],
    };
  }
}
