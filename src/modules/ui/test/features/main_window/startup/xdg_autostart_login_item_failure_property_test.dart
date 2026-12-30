import 'dart:io';
import 'dart:math';

import 'package:agent_orchestration/shared/background/login_item.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../shared/background/support/autostart_folders.dart';
import '../../../support/random_inputs.dart';
import 'support/random_autostart_places.dart';

const int _iterations = 10;
const String _partSeparator = ': ';

bool _namesEntryOrOneOfItsFolders(String message, String entryPath) {
  String path = entryPath;
  while (path.length > 1) {
    if (message.contains('$_partSeparator$path$_partSeparator')) {
      return true;
    }
    path = File(path).parent.path;
  }
  return false;
}

bool _endsWithReason(String message) {
  final String reason = message.split(_partSeparator).last;
  return reason.trim().isNotEmpty;
}

Matcher _throwsExplainedFileProblem({
  required String problem,
  required String entryPath,
}) {
  return throwsA(
    isA<StateError>().having(
      (StateError error) => error.message,
      'message',
      allOf(
        startsWith('$problem$_partSeparator'),
        isNot(contains('${_partSeparator}null')),
        predicate<String>(
          (String message) => _namesEntryOrOneOfItsFolders(message, entryPath),
          'names the entry or one of its folders',
        ),
        predicate<String>(_endsWithReason, 'ends with a reason'),
      ),
    ),
  );
}

Future<String> _readOperatingSystemReason(Future<void> operation) async {
  try {
    await operation;
  } on FileSystemException catch (failure) {
    final OSError? operatingSystemError = failure.osError;
    if (operatingSystemError == null) {
      fail('the file system gave no operating system reason');
    }
    return operatingSystemError.message;
  }
  fail('the operation did not fail');
}

void main() {
  test(
    'test_describe_file_problem_property_register_names_path_and_reason',
    () async {
      final Random random = seededRandom(48701);

      for (int i = 0; i < _iterations; i += 1) {
        final AutostartPlace place = randomAutostartPlace(random);
        if (random.nextBool()) {
          blockWithFile(pickFolderAboveEntry(random, place));
        } else {
          blockWithFolder(place.entryPath);
        }

        await expectLater(
          buildRandomLoginItem(random, place).register(),
          _throwsExplainedFileProblem(
            problem: startAtLoginProblem,
            entryPath: place.entryPath,
          ),
        );
      }
    },
  );

  test(
    'test_describe_file_problem_property_unregister_names_path_and_reason',
    () async {
      final Random random = seededRandom(48702);

      for (int i = 0; i < _iterations; i += 1) {
        final AutostartPlace place = randomAutostartPlace(random);
        blockWithFolder(place.entryPath);

        await expectLater(
          buildRandomLoginItem(random, place).unregister(),
          _throwsExplainedFileProblem(
            problem: stopStartingAtLoginProblem,
            entryPath: place.entryPath,
          ),
        );
      }
    },
  );

  test(
    'test_describe_file_problem_property_reason_is_the_system_reason',
    () async {
      final Random random = seededRandom(48703);

      for (int i = 0; i < _iterations; i += 1) {
        final AutostartPlace place = randomAutostartPlace(random);
        blockWithFolder(place.entryPath);
        final String systemReason = await _readOperatingSystemReason(
          File(place.entryPath).delete(),
        );

        await expectLater(
          buildRandomLoginItem(random, place).unregister(),
          throwsA(
            isA<StateError>().having(
              (StateError error) => error.message,
              'message',
              endsWith('$_partSeparator$systemReason'),
            ),
          ),
        );
      }
    },
  );
}
