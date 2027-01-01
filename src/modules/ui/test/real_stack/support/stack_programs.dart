import 'dart:io';

import '../../shared/bridge/support/host_node_files.dart';

String? findRealStackSkipReason() {
  final List<String> requiredFiles = <String>[
    hostLibraryPath(),
    serverProgramPath(),
    nodeHostProgramPath(),
  ];
  for (final String requiredFile in requiredFiles) {
    if (!File(requiredFile).existsSync()) {
      return '$requiredFile is missing; run scripts/build-rust-host.sh first';
    }
  }
  return null;
}
