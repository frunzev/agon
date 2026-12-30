import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';

import '../support/gallery/gallery_moments.dart';

Device buildPairedComputer({
  required DeviceId id,
  required String name,
  required DeviceRole role,
  required DeviceId? approvedBy,
  required WorkspaceId workspaceId,
}) {
  return Device(
    id: id,
    name: name,
    role: role,
    kind: DeviceKind.computer,
    keyKind: HardwareKeyKind.secureEnclave,
    signingPublicKey: const <int>[],
    sealingPublicKey: const <int>[],
    workspaces: <WorkspaceId>[workspaceId],
    workspacesNamedByServer: <WorkspaceId>[workspaceId],
    pairedAt: galleryNow,
    approvedBy: approvedBy,
    lastSeen: galleryNow,
    revoked: false,
  );
}
