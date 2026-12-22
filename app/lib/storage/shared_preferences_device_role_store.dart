import 'package:shared_preferences/shared_preferences.dart';

import 'package:agent_orchestration/data/models/device.dart';
import 'package:agent_orchestration/startup/device_role_store.dart';

const String _deviceRoleKey = 'device_role';

final class SharedPreferencesDeviceRoleStore implements DeviceRoleStore {
  const SharedPreferencesDeviceRoleStore();

  Future<DeviceRole?> readRememberedRole() async {
    final SharedPreferences preferences =
        await SharedPreferences.getInstance();
    final String? storedRole = preferences.getString(_deviceRoleKey);
    if (storedRole == null) {
      return null;
    }
    return DeviceRole.decode(storedRole);
  }

  @override
  Future<void> rememberRole(DeviceRole role) async {
    final SharedPreferences preferences =
        await SharedPreferences.getInstance();
    await preferences.setString(_deviceRoleKey, role.wireName);
  }

  Future<void> forgetRole() async {
    final SharedPreferences preferences =
        await SharedPreferences.getInstance();
    await preferences.remove(_deviceRoleKey);
  }
}
