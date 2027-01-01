import 'package:agent_orchestration/shared/bridge/codecs/device_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/identifier_codecs.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/server_group_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/workspace_values.dart';
import 'package:agent_orchestration/shared/bridge/node/runner_settings.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';

enum HostingProblemKind implements WireNamed {
  portUnavailable('port_unavailable'),
  recordDamaged('record_damaged'),
  serverFailed('server_failed');

  HostingProblemKind(this.wireName);

  @override
  final String wireName;

  static HostingProblemKind decode(Object? json) {
    return decodeWireName(values, json);
  }
}

final class AccountSummary implements JsonEncodable {
  AccountSummary({required this.device, required List<Workspace> workspaces})
    : workspaces = List<Workspace>.unmodifiable(workspaces);

  factory AccountSummary.fromJson(Object? json) {
    final JsonObject fields = decodeObject(json);
    return AccountSummary(
      device: readField(fields, 'device', decodeDevice),
      workspaces: readListField(fields, 'workspaces', Workspace.fromJson),
    );
  }

  final Device device;
  final List<Workspace> workspaces;

  @override
  JsonObject toJson() {
    return <String, Object?>{
      'device': encodeDevice(device),
      'workspaces': encodeList(workspaces),
    };
  }
}

Set<DeviceId> _readDeviceIds(JsonObject fields, String name) {
  return readListField(fields, name, decodeDeviceId).toSet();
}

List<String> _encodeDeviceIds(Set<DeviceId> deviceIds) {
  return <String>[for (final DeviceId deviceId in deviceIds) deviceId.value];
}

final class ServerHealthView implements JsonEncodable {
  const ServerHealthView({
    required this.reachable,
    required this.checkedAt,
    required this.problem,
    required this.oldCopySavedAt,
    required this.answeringDevices,
  });

  factory ServerHealthView.fromJson(Object? json) {
    final JsonObject fields = decodeObject(json);
    return ServerHealthView(
      reachable: readField(fields, 'reachable', decodeFlag),
      checkedAt: readField(fields, 'checked_at', decodeMoment),
      problem: readOptionalField(fields, 'problem', decodeText),
      oldCopySavedAt: readOptionalField(
        fields,
        'old_copy_saved_at',
        decodeMoment,
      ),
      answeringDevices: _readDeviceIds(fields, 'answering_devices'),
    );
  }

  final bool reachable;
  final DateTime checkedAt;
  final String? problem;
  final DateTime? oldCopySavedAt;
  final Set<DeviceId> answeringDevices;

  @override
  JsonObject toJson() {
    return <String, Object?>{
      'reachable': reachable,
      'checked_at': encodeMoment(checkedAt),
      'problem': problem,
      'old_copy_saved_at': encodeOptionalMoment(oldCopySavedAt),
      'answering_devices': _encodeDeviceIds(answeringDevices),
    };
  }
}

final class PendingJoin implements JsonEncodable {
  const PendingJoin({
    required this.joinId,
    required this.displayCode,
    required this.role,
  });

  factory PendingJoin.fromJson(Object? json) {
    final JsonObject fields = decodeObject(json);
    return PendingJoin(
      joinId: readField(fields, 'join_id', decodeText),
      displayCode: readField(fields, 'display_code', decodeText),
      role: readOptionalField(fields, 'role', DeviceRole.decode),
    );
  }

  final String joinId;
  final String displayCode;
  final DeviceRole? role;

  @override
  JsonObject toJson() {
    return <String, Object?>{
      'join_id': joinId,
      'display_code': displayCode,
      'role': role?.wireName,
    };
  }
}

const int _endpointPublicKeyLength = 32;

List<int> _decodeEndpointPublicKey(Object? json) {
  final List<int> key = decodeList(json, decodeByte);
  if (key.length != _endpointPublicKeyLength) {
    throw FormatException(
      'expected a $_endpointPublicKeyLength byte endpoint key, '
      'found ${key.length} bytes',
    );
  }
  return key;
}

final class PeerAddress implements JsonEncodable {
  PeerAddress({
    required List<int> endpointPublicKey,
    required List<String> directAddresses,
  }) : endpointPublicKey = List<int>.unmodifiable(endpointPublicKey),
       directAddresses = List<String>.unmodifiable(directAddresses);

  factory PeerAddress.fromJson(Object? json) {
    final JsonObject fields = decodeObject(json);
    return PeerAddress(
      endpointPublicKey: readField(
        fields,
        'endpoint_public_key',
        _decodeEndpointPublicKey,
      ),
      directAddresses: readListField(fields, 'direct_addresses', decodeText),
    );
  }

  final List<int> endpointPublicKey;
  final List<String> directAddresses;

  @override
  JsonObject toJson() {
    return <String, Object?>{
      'endpoint_public_key': endpointPublicKey,
      'direct_addresses': directAddresses,
    };
  }
}

final class PeerAnnouncement implements JsonEncodable {
  const PeerAnnouncement({
    required this.publishedAddress,
    required this.problem,
  });

  factory PeerAnnouncement.fromJson(Object? json) {
    final JsonObject fields = decodeObject(json);
    return PeerAnnouncement(
      publishedAddress: readOptionalField(
        fields,
        'published_address',
        PeerAddress.fromJson,
      ),
      problem: readOptionalField(fields, 'problem', decodeText),
    );
  }

  final PeerAddress? publishedAddress;
  final String? problem;

  @override
  JsonObject toJson() {
    return <String, Object?>{
      'published_address': publishedAddress?.toJson(),
      'problem': problem,
    };
  }
}

final class StatusView implements JsonEncodable {
  const StatusView({
    required this.serverAddress,
    required this.serverReachable,
    required this.hostedServerAddress,
    required this.hostingProblem,
    required this.hostingProblemKind,
    required this.deviceId,
    required this.account,
    required this.pendingJoin,
    required this.peer,
    required this.runnerSettings,
    required this.appServers,
    required this.offlineDevices,
    required this.answeringDevices,
  });

  factory StatusView.fromJson(Object? json) {
    final JsonObject fields = decodeObject(json);
    return StatusView(
      serverAddress: readOptionalField(fields, 'server_address', decodeText),
      serverReachable: readField(fields, 'server_reachable', decodeFlag),
      hostedServerAddress: readOptionalField(
        fields,
        'hosted_server_address',
        decodeText,
      ),
      hostingProblem: readOptionalField(fields, 'hosting_problem', decodeText),
      hostingProblemKind: readOptionalField(
        fields,
        'hosting_problem_kind',
        HostingProblemKind.decode,
      ),
      deviceId: readOptionalField(fields, 'device_id', decodeDeviceId),
      account: readOptionalField(fields, 'account', AccountSummary.fromJson),
      pendingJoin: readOptionalField(
        fields,
        'pending_join',
        PendingJoin.fromJson,
      ),
      peer: readOptionalField(fields, 'peer', PeerAnnouncement.fromJson),
      runnerSettings: readOptionalField(
        fields,
        'runner_settings',
        RunnerSettings.fromJson,
      ),
      appServers: readField(fields, 'app_servers', AppServersView.fromJson),
      offlineDevices: _readDeviceIds(fields, 'offline_devices'),
      answeringDevices: _readDeviceIds(fields, 'answering_devices'),
    );
  }

  final String? serverAddress;
  final bool serverReachable;
  final String? hostedServerAddress;
  final String? hostingProblem;
  final HostingProblemKind? hostingProblemKind;
  final DeviceId? deviceId;
  final AccountSummary? account;
  final PendingJoin? pendingJoin;
  final PeerAnnouncement? peer;
  final RunnerSettings? runnerSettings;
  final AppServersView appServers;
  final Set<DeviceId> offlineDevices;
  final Set<DeviceId> answeringDevices;

  @override
  JsonObject toJson() {
    return <String, Object?>{
      'server_address': serverAddress,
      'server_reachable': serverReachable,
      'hosted_server_address': hostedServerAddress,
      'hosting_problem': hostingProblem,
      'hosting_problem_kind': hostingProblemKind?.wireName,
      'device_id': deviceId?.value,
      'account': account?.toJson(),
      'pending_join': pendingJoin?.toJson(),
      'peer': peer?.toJson(),
      'runner_settings': runnerSettings?.toJson(),
      'app_servers': appServers.toJson(),
      'offline_devices': _encodeDeviceIds(offlineDevices),
      'answering_devices': _encodeDeviceIds(answeringDevices),
    };
  }
}
