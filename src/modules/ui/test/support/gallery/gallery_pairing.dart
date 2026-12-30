import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/pairing.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';

import 'gallery_moments.dart';
import 'gallery_workspaces.dart';

const String _pairingCode = '4F7K2-Q9XMD';
const Duration _pairingLifetime = Duration(minutes: 5);
const Duration _pairingAge = Duration(seconds: 8);

final PairingSession galleryPairingSession = PairingSession(
  code: _pairingCode,
  serverAddress: galleryAppServerStatus.address,
  expiresAt: galleryNow.subtract(_pairingAge).add(_pairingLifetime),
);

final PairingRequest galleryPairingRequest = PairingRequest(
  deviceName: 'mac-mini',
  role: DeviceRole.runner,
  keyKind: HardwareKeyKind.secureEnclave,
  codeUsed: _pairingCode,
  fingerprintWords: const <String>['maple', 'orbit', 'cedar', 'lantern'],
  link: RunnerLink.localNetwork,
  replacedDeviceName: null,
);

final PairingOutcome galleryPairingOutcome = PairingOutcome(
  deviceName: 'mac-mini',
  role: DeviceRole.runner,
  workspaceNames: const <String>['acme'],
  runnerLabels: const <String>['mac', 'arm64'],
  approverName: 'air-laptop',
);
