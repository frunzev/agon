import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/shared/data/rules/local_folder_address.dart';

const String _deviceSeparator = ':';
const String _deviceIdProblem = 'This is not a device id';
const String _folderPathProblem =
    'Choose an absolute folder with no control character, empty part, '
    '. or .. part';
final RegExp _deviceIdText = RegExp(r'^[a-z0-9-]+$');

String renderLocalFolderAddress({
  required DeviceId deviceId,
  required String path,
}) {
  if (!_deviceIdText.hasMatch(deviceId.value)) {
    throw ArgumentError.value(deviceId.value, 'deviceId', _deviceIdProblem);
  }
  final String? folderPath = normalizeFolderPath(path);
  if (folderPath == null) {
    throw PeopleFacingRefusal(_folderPathProblem);
  }
  return '$localAddressPrefix${deviceId.value}$_deviceSeparator$folderPath';
}
