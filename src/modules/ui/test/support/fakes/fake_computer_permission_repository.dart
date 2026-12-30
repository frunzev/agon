import 'package:agent_orchestration/shared/data/models/computer_permission.dart';
import 'package:agent_orchestration/shared/data/repository/computer_permission_repository.dart';

final class FakeComputerPermissionRepository
    implements ComputerPermissionRepository {
  FakeComputerPermissionRepository({
    Iterable<ComputerPermission> allowed = const <ComputerPermission>[],
  }) : allowed = allowed.toSet();

  final Set<ComputerPermission> allowed;

  @override
  Future<bool> readIsAllowed(ComputerPermission permission) async {
    return allowed.contains(permission);
  }

  @override
  Future<void> choosePermission(
    ComputerPermission permission, {
    required bool isAllowed,
  }) async {
    if (isAllowed) {
      allowed.add(permission);
    } else {
      allowed.remove(permission);
    }
  }
}
