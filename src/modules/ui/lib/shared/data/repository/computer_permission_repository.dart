import 'package:agent_orchestration/shared/data/models/computer_permission.dart';

abstract interface class ComputerPermissionRepository {
  Future<bool> readIsAllowed(ComputerPermission permission);

  Future<void> choosePermission(
    ComputerPermission permission, {
    required bool isAllowed,
  });
}
