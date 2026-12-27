import 'dart:ffi';
import 'dart:io';
import 'dart:math';

import 'package:ffi/ffi.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/random_inputs.dart';
import 'support/fake_agent_surroundings.dart';

typedef _ReadVariable = Pointer<Utf8> Function(Pointer<Utf8> name);

const List<String> _agentPrograms = <String>['claude', 'codex', 'gemini'];
const String _searchProgram = '/usr/bin/which';
const String _fakeAgentFolder = '/test/real_stack/fake_agent/';

String? _readProcessVariable(String name) {
  final _ReadVariable readVariable = DynamicLibrary.process()
      .lookupFunction<_ReadVariable, _ReadVariable>('getenv');
  final Pointer<Utf8> nativeName = name.toNativeUtf8();
  try {
    final Pointer<Utf8> found = readVariable(nativeName);
    return found == nullptr ? null : found.toDartString();
  } finally {
    malloc.free(nativeName);
  }
}

FakeAgentSurroundings _prepareRandomSurroundings(Random random) {
  final Directory parent = Directory.systemTemp.createTempSync(
    'fake_surroundings_${random.nextInt(propertyIterations)}_',
  );
  addTearDown(() => parent.deleteSync(recursive: true));
  return FakeAgentSurroundings.prepareIn(parent);
}

void main() {
  test(
    'test_fake_agent_surroundings_property_only_fake_agents_are_found',
    () async {
      final Random random = seededRandom(8321);

      for (int i = 0; i < propertyIterations ~/ 10; i += 1) {
        final FakeAgentSurroundings surroundings = _prepareRandomSurroundings(
          random,
        );

        for (final String program in _agentPrograms) {
          final ProcessResult search = await Process.run(
            _searchProgram,
            <String>['-a', program],
            environment: surroundings.environment,
            includeParentEnvironment: false,
          );
          final Iterable<String> foundPrograms = '${search.stdout}'
              .split('\n')
              .where((String line) => line.isNotEmpty);

          for (final String foundProgram in foundPrograms) {
            expect(foundProgram, contains(_fakeAgentFolder));
          }
        }
        expect(surroundings.home.listSync(), isEmpty);
      }
    },
  );

  test(
    'test_enter_fake_agent_surroundings_property_this_process_follows_them',
    () {
      final Random random = seededRandom(8322);

      for (int i = 0; i < propertyIterations ~/ 10; i += 1) {
        final FakeAgentSurroundings surroundings = _prepareRandomSurroundings(
          random,
        );

        enterFakeAgentSurroundings(surroundings);

        for (final MapEntry<String, String> variable
            in surroundings.environment.entries) {
          expect(_readProcessVariable(variable.key), variable.value);
        }
      }
    },
  );
}
