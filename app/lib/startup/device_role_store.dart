import 'package:agent_orchestration/data/models/device.dart';

abstract interface class DeviceRoleStore {
  Future<void> rememberRole(DeviceRole role);
}
