import 'package:agent_orchestration/features/devices/api.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:flutter/foundation.dart';

AppRoute chooseFirstSetupRoute(TargetPlatform platform) {
  final List<DeviceRole> roles = listSetupRoles(platform);
  if (roles.length == 1) {
    return PairingCodeEntryRoute(roles.single);
  }
  return const SetupRoleRoute();
}
