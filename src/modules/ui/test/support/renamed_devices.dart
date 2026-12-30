import 'package:agent_orchestration/shared/data/models/device.dart';

Device renameDevice(Device device, String name) {
  return Device(
    id: device.id,
    name: name,
    role: device.role,
    kind: device.kind,
    keyKind: device.keyKind,
    signingPublicKey: device.signingPublicKey,
    sealingPublicKey: device.sealingPublicKey,
    workspaces: device.workspaces,
    workspacesNamedByServer: device.workspacesNamedByServer,
    pairedAt: device.pairedAt,
    approvedBy: device.approvedBy,
    lastSeen: device.lastSeen,
    revoked: device.revoked,
  );
}
