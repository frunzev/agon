import 'package:agent_orchestration/data/models/device.dart';
import 'package:agent_orchestration/startup/device_role_store.dart';

final class MemoryDeviceRoleStore implements DeviceRoleStore {
  DeviceRole? rememberedRole;

  @override
  Future<void> rememberRole(DeviceRole role) async {
    rememberedRole = role;
  }
}
