const String _pathSeparator = '/';
const String repositoryRootFolder = '';

String fileNameOf(String path) {
  final int separatorIndex = path.lastIndexOf(_pathSeparator);

  return path.substring(separatorIndex + 1);
}

String joinRepositoryPath(String folder, String name) {
  if (folder.isEmpty) {
    return name;
  }
  return '$folder$_pathSeparator$name';
}

List<String> listAncestorFolders(String path) {
  final List<String> segments = path.split(_pathSeparator);
  final List<String> ancestors = <String>[repositoryRootFolder];

  for (int index = 1; index < segments.length; index += 1) {
    ancestors.add(segments.sublist(0, index).join(_pathSeparator));
  }

  return ancestors;
}

List<String> describeBreadcrumb(String repositoryPath, String filePath) {
  final List<String> segments = filePath.split(_pathSeparator);
  final List<String> folderNames = segments.sublist(0, segments.length - 1);

  return <String>[repositoryPath, ...folderNames];
}
