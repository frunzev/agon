import 'package:agent_orchestration/shared/data/models/app_server_group.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';

ServerStanding? findDeviceStanding(AppServerGroup group, DeviceId deviceId) {
  for (final AppServerMember member in group.members) {
    if (member.deviceId == deviceId) {
      return member.standing;
    }
  }
  return null;
}
