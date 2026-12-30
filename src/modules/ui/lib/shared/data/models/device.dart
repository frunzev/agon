import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/wire_named.dart';

enum DeviceRole implements WireNamed {
  client('client', 'Client'),
  runner('runner', 'Runner'),
  clientAndRunner('client_and_runner', 'Client and runner');

  DeviceRole(this.wireName, this.label);

  @override
  final String wireName;
  final String label;

  static DeviceRole decode(Object? json) => decodeWireName(values, json);
}

enum DeviceKind implements WireNamed {
  computer('computer', 'Computer'),
  phone('phone', 'Phone');

  DeviceKind(this.wireName, this.label);

  @override
  final String wireName;
  final String label;

  static DeviceKind decode(Object? json) => decodeWireName(values, json);
}

enum HardwareKeyKind implements WireNamed {
  secureEnclave('secure_enclave', 'Secure Enclave'),
  tpm('tpm', 'TPM 2.0'),
  strongBox('strong_box', 'StrongBox'),
  software('software', 'Software key');

  HardwareKeyKind(this.wireName, this.label);

  @override
  final String wireName;
  final String label;

  static HardwareKeyKind decode(Object? json) => decodeWireName(values, json);
}

final class Device {
  Device({
    required this.id,
    required this.name,
    required this.role,
    required this.kind,
    required this.keyKind,
    required List<int> signingPublicKey,
    required List<int> sealingPublicKey,
    required List<WorkspaceId> workspaces,
    required List<WorkspaceId> workspacesNamedByServer,
    required this.pairedAt,
    required this.approvedBy,
    required this.lastSeen,
    required this.revoked,
  }) : signingPublicKey = List<int>.unmodifiable(signingPublicKey),
       sealingPublicKey = List<int>.unmodifiable(sealingPublicKey),
       workspaces = List<WorkspaceId>.unmodifiable(workspaces),
       workspacesNamedByServer = List<WorkspaceId>.unmodifiable(
         workspacesNamedByServer,
       );

  final DeviceId id;
  final String name;
  final DeviceRole role;
  final DeviceKind kind;
  final HardwareKeyKind keyKind;
  final List<int> signingPublicKey;
  final List<int> sealingPublicKey;
  final List<WorkspaceId> workspaces;
  final List<WorkspaceId> workspacesNamedByServer;
  final DateTime pairedAt;
  final DeviceId? approvedBy;
  final DateTime lastSeen;
  final bool revoked;
}
