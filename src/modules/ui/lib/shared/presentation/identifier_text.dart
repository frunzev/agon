import 'package:agent_orchestration/shared/data/rules/local_folder_address.dart';

const int _keptEndLength = 4;
const String _ellipsis = '…';
const String _pathSeparator = '/';
const int _hostedPathSegmentCount = 3;

String shortenIdentifier(String identifier) {
  final List<int> characters = identifier.runes.toList();
  if (characters.length <= _keptEndLength * 2 + 1) {
    return identifier;
  }

  final String start = String.fromCharCodes(characters, 0, _keptEndLength);
  final String end = String.fromCharCodes(
    characters,
    characters.length - _keptEndLength,
  );

  return '$start$_ellipsis$end';
}

String describeRepositoryPath(String address) {
  final LocalFolderAddress? folder = parseLocalFolderAddress(address);
  if (folder != null) {
    return describeFolderName(folder.path);
  }

  final List<String> segments = address.split(_pathSeparator);
  if (segments.length < _hostedPathSegmentCount) {
    return address;
  }

  return segments.skip(1).join(_pathSeparator);
}
