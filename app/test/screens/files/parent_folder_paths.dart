const String _pathSeparator = '/';
const String _rootFolder = '';

String parentFolderOf(String path) {
  final int separatorIndex = path.lastIndexOf(_pathSeparator);
  if (separatorIndex < 0) {
    return _rootFolder;
  }
  return path.substring(0, separatorIndex);
}
