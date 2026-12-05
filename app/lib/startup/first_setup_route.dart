import 'package:flutter/foundation.dart';

import 'package:agent_orchestration/data/models/device.dart';
import 'package:agent_orchestration/screens/setup/server_hosting.dart';
import 'package:agent_orchestration/shell/app_route.dart';

AppRoute chooseFirstSetupRoute(TargetPlatform platform) {
  final List<DeviceRole> roles = listSetupRoles(platform);
  if (roles.length == 1) {
    return PairingCodeEntryRoute(roles.single);
  }
  return const SetupRoleRoute();
}
