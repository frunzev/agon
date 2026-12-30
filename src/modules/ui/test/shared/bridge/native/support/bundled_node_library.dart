import 'dart:io';

import 'package:agent_orchestration/features/main_window/startup/native_library_source.dart';
import 'package:agent_orchestration/shared/bridge/native/node_entry_point.dart';

final String _bundledLibraryRelativePath = Platform.isLinux
    ? 'linux/native/liborchestration_ffi.so'
    : 'macos/native/liborchestration_ffi.dylib';
const String notStartedMessagePrefix = 'the node has not started';
const String invalidConfigurationMessage = 'invalid configuration';

List<String> listNodeSymbols() {
  final List<String> symbols = <String>[stopSymbol, freeStringSymbol];
  for (final NodeEntryPoint entryPoint in NodeEntryPoint.values) {
    symbols.add(entryPoint.symbol);
  }
  return symbols;
}

String bundledLibraryPath() {
  return File(_bundledLibraryRelativePath).absolute.path;
}

LibraryFile bundledLibraryFile() {
  return LibraryFile(path: bundledLibraryPath());
}

String? readBundledLibrarySkipReason() {
  if (!Platform.isMacOS && !Platform.isLinux) {
    return 'the bundled node library is only built for macOS and Linux';
  }
  if (!File(_bundledLibraryRelativePath).existsSync()) {
    return 'the bundled node library $_bundledLibraryRelativePath is missing';
  }
  return null;
}
