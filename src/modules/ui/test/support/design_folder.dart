import 'dart:io';

const String designFolder = '../../../docs/design';

String? readDesignFolderSkipReason() {
  if (Directory(designFolder).existsSync()) {
    return null;
  }
  return 'the design pages are not in git, so $designFolder is missing';
}
