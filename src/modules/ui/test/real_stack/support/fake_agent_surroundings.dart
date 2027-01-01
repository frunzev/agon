import 'dart:ffi';
import 'dart:io';

import 'package:ffi/ffi.dart';

import 'stand_in_sandbox_engine.dart';

typedef _NativeSetVariable = Int32 Function(
  Pointer<Utf8> name,
  Pointer<Utf8> text,
  Int32 replaces,
);
typedef _SetVariable = int Function(
  Pointer<Utf8> name,
  Pointer<Utf8> text,
  int replaces,
);

const String _fakeAgentFolder = 'test/real_stack/fake_agent';
const String _sandboxFolder = 'start/device/tests/fixtures/sandbox_bin';
const String _systemProgramFolders = '/usr/bin:/bin:/usr/sbin:/sbin';
const String _shellProgram = '/bin/sh';
const int _replaceEarlierText = 1;

final class FakeAgentSurroundings {
  const FakeAgentSurroundings._({
    required this.home,
    required this.records,
    required this.sandboxEngine,
  });

  factory FakeAgentSurroundings.prepareIn(Directory deviceDirectory) {
    final Directory records = Directory('${deviceDirectory.path}/records')
      ..createSync();
    return FakeAgentSurroundings._(
      home: Directory('${deviceDirectory.path}/home')..createSync(),
      records: records,
      sandboxEngine: StandInSandboxEngine.prepareIn(
        deviceDirectory,
        records: records,
      ),
    );
  }

  final Directory home;
  final Directory records;
  final StandInSandboxEngine sandboxEngine;

  Map<String, String> get environment {
    final Directory app = Directory.current;
    final String fakeAgentPath = '${app.path}/$_fakeAgentFolder';
    final String sandboxPath = '${app.parent.parent.path}/$_sandboxFolder';
    final List<String> programFolders = <String>[
      sandboxEngine.programs.path,
      fakeAgentPath,
      sandboxPath,
      _systemProgramFolders,
    ];
    return <String, String>{
      'PATH': programFolders.join(':'),
      'HOME': home.path,
      'SHELL': _shellProgram,
      'TMPDIR': Directory.systemTemp.path,
      'AGENT_RECORDS': records.path,
    };
  }
}

void enterFakeAgentSurroundings(FakeAgentSurroundings surroundings) {
  final _SetVariable setVariable = DynamicLibrary.process()
      .lookupFunction<_NativeSetVariable, _SetVariable>('setenv');
  for (final MapEntry<String, String> variable
      in surroundings.environment.entries) {
    final Pointer<Utf8> name = variable.key.toNativeUtf8();
    final Pointer<Utf8> text = variable.value.toNativeUtf8();
    final int problemNumber = setVariable(name, text, _replaceEarlierText);
    malloc
      ..free(name)
      ..free(text);
    if (problemNumber != 0) {
      throw StateError('This process refused the variable ${variable.key}');
    }
  }
}
