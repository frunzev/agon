import 'package:agent_orchestration/features/devices/api.dart';
import 'package:agent_orchestration/shared/bridge/codecs/account_values.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:flutter/foundation.dart';

AppRoute chooseFirstSetupRoute(
  TargetPlatform platform, {
  PendingJoin? savedJoin,
}) {
  final List<DeviceRole> roles = listSetupRoles(platform);
  if (savedJoin != null) {
    return PairingCodeEntryRoute(
      savedJoin.role ?? roles.first,
      continuesSavedJoin: true,
    );
  }
  if (roles.length == 1) {
    return PairingCodeEntryRoute(roles.single);
  }
  return const SetupRoleRoute();
}
