import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/wire_named.dart';

enum ServerStanding implements WireNamed {
  active('active'),
  backup('backup');

  ServerStanding(this.wireName);

  @override
  final String wireName;

  static ServerStanding decode(Object? json) => decodeWireName(values, json);
}

enum ThisDeviceStanding implements WireNamed {
  active('active'),
  backup('backup'),
  none('none');

  ThisDeviceStanding(this.wireName);

  @override
  final String wireName;

  static ThisDeviceStanding decode(Object? json) =>
      decodeWireName(values, json);
}

final class BackupCopy {
  const BackupCopy({required this.changesBehind, required this.verifiedAt});

  final int changesBehind;
  final DateTime verifiedAt;
}

final class AppServerMember {
  const AppServerMember({
    required this.deviceId,
    required this.standing,
    required this.copy,
  });

  final DeviceId deviceId;
  final ServerStanding standing;
  final BackupCopy? copy;
}

final class AppServerGroup {
  AppServerGroup({
    required List<AppServerMember> members,
    required this.thisDeviceStanding,
    required this.canKeepBackup,
    Set<DeviceId> requestedBackups = const <DeviceId>{},
  }) : members = List<AppServerMember>.unmodifiable(members),
       requestedBackups = Set<DeviceId>.unmodifiable(requestedBackups);

  final List<AppServerMember> members;
  final ThisDeviceStanding thisDeviceStanding;
  final bool canKeepBackup;
  final Set<DeviceId> requestedBackups;
}
