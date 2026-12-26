const List<String> galleryHomeTerminalLines = <String>[
  r'~ $ uptime',
  '14:12  up 12 days, 3 users, load averages: 2.10 1.90 1.80',
  r"~ $ docker ps --format '{{.Names}}'",
  'agon-run-42-build-ios',
  r'~ $ ',
];

const List<String> galleryTaskTerminalLines = <String>[
  r'~/projects/app $ git status',
  'On branch task/ship-release-2-4-9e07',
  'nothing to commit, working tree clean',
  r'~/projects/app $ xcodebuild -version',
  'Xcode 16.4',
  r'~/projects/app $ ',
];
