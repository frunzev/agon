import 'dart:io';

const String _engineFixture =
    'agents/tests/device/fixtures/sandbox_engine/sbx.sh';
const String _engineName = 'sbx';
const String _programsFolderName = 'programs';
const String _stateFolderName = 'sandbox-engine';
const String _templatesFileName = 'templates.txt';
const String _preparedTemplate = 'agon-agents:sandbox-1\n';
const String _machinesFolderName = 'machines';
const String _executableMode = '755';

final class StandInSandboxEngine {
  const StandInSandboxEngine._({required this.programs, required this.state});

  factory StandInSandboxEngine.prepareIn(
    Directory deviceDirectory, {
    required Directory records,
  }) {
    final String root = deviceDirectory.path;
    final StandInSandboxEngine engine = StandInSandboxEngine._(
      programs: Directory('$root/$_programsFolderName')..createSync(),
      state: Directory('$root/$_stateFolderName')..createSync(),
    );
    final String fixture = '${Directory.current.parent.path}/$_engineFixture';
    final File program = File('${engine.programs.path}/$_engineName')
      ..writeAsStringSync(
        '#!/bin/sh\n'
        "export AGENT_RECORDS='${records.path}'\n"
        "export ENGINE_STATE='${engine.state.path}'\n"
        "exec sh '$fixture' \"\$@\"\n",
      );
    Process.runSync('chmod', <String>[_executableMode, program.path]);
    engine._templates.writeAsStringSync(_preparedTemplate);
    return engine;
  }

  final Directory programs;
  final Directory state;

  File get _templates => File('${state.path}/$_templatesFileName');

  Directory get machines => Directory('${state.path}/$_machinesFolderName');

  void forgetTemplate() {
    _templates.writeAsStringSync('');
  }
}
