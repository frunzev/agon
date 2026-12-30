import 'package:agent_orchestration/shared/data/models/pairing.dart';
import 'package:agent_orchestration/shared/presentation/device_text.dart';

const String pairDeviceTitle = 'Pair a device';

String describePairingApproval(String deviceName) => 'Approve $deviceName?';

String describeJoinRequest(PairingRequest request) {
  final String role = describeRoleWithArticle(request.role);
  final String? replacedDeviceName = request.replacedDeviceName;
  if (replacedDeviceName == null) {
    return 'It wants to join as $role.';
  }
  return 'It wants to join as $role. It is the same device as '
      '$replacedDeviceName, so it replaces that one.';
}
