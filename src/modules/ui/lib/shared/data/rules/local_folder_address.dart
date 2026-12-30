import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/rules/control_characters.dart';
import 'package:agent_orchestration/shared/data/rules/unicode_white_space.dart';

const String localAddressPrefix = 'local:';
const String _deviceSeparator = ':';
const String _unixRoot = '/';
const List<String> _reservedFolderParts = <String>['.', '..'];
final RegExp _folderSeparators = RegExp(r'[\\/]');
final RegExp _driveRoot = RegExp(r'^[A-Za-z]:[\\/]');
final RegExp _deviceIdText = RegExp(r'^[a-z0-9-]+$');
final RegExp _trailingNoise = RegExp(
  '(?:$unicodeWhiteSpaceCharacter|[\\\\/])+\$',
);

final class LocalFolderAddress {
  const LocalFolderAddress({required this.deviceId, required this.path});

  final DeviceId deviceId;
  final String path;
}

LocalFolderAddress? parseLocalFolderAddress(String address) {
  if (!address.startsWith(localAddressPrefix)) {
    return null;
  }

  final String deviceAndPath = address.substring(localAddressPrefix.length);
  final int separatorIndex = deviceAndPath.indexOf(_deviceSeparator);
  if (separatorIndex < 0) {
    return null;
  }

  final String deviceText = deviceAndPath.substring(0, separatorIndex);
  final String pathText = deviceAndPath.substring(separatorIndex + 1);
  final String? path = normalizeFolderPath(pathText);
  if (!_deviceIdText.hasMatch(deviceText) || path == null) {
    return null;
  }
  return LocalFolderAddress(deviceId: DeviceId(deviceText), path: path);
}

String? normalizeFolderPath(String path) {
  final String trimmedPath = trimUnicodeWhiteSpace(path);
  final String? root = _findFolderRoot(trimmedPath);
  if (root == null || hasControlCharacter(trimmedPath)) {
    return null;
  }

  final String belowRoot = trimmedPath
      .substring(root.length)
      .replaceFirst(_trailingNoise, '');
  final List<String> parts = belowRoot.split(_folderSeparators);
  if (parts.any(_isUnsafeFolderPart)) {
    return null;
  }
  return '$root$belowRoot';
}

String? _findFolderRoot(String path) {
  if (path.startsWith(_unixRoot)) {
    return _unixRoot;
  }
  return _driveRoot.firstMatch(path)?.group(0);
}

bool _isUnsafeFolderPart(String part) {
  return part.isEmpty || _reservedFolderParts.contains(part);
}

String describeFolderName(String path) {
  final List<String> namedParts = <String>[
    for (final String part in path.split(_folderSeparators))
      if (part.isNotEmpty) part,
  ];
  if (namedParts.isEmpty) {
    return path;
  }
  return namedParts.last;
}
