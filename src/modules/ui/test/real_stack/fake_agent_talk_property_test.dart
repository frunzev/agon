import 'dart:convert';
import 'dart:io';
import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/random_inputs.dart';
import 'support/fake_agent_surroundings.dart';

const String _program = 'test/real_stack/fake_agent/claude';
const String _accountFolderVariable = 'CLAUDE_CONFIG_DIR';
const List<String> _conversingOptions = <String>[
  '--input-format',
  'stream-json',
];
const int _rounds = 8;
const int _largestNumber = 100000;

typedef _Surroundings = ({FakeAgentSurroundings fake, Directory taskFolder});

_Surroundings _prepareSurroundings() {
  final Directory testFolder = Directory.systemTemp.createTempSync(
    'fake_agent_talk_',
  );
  addTearDown(() => testFolder.deleteSync(recursive: true));
  return (
    fake: FakeAgentSurroundings.prepareIn(testFolder),
    taskFolder: Directory('${testFolder.path}/task')..createSync(),
  );
}

Future<ProcessResult> _runFakeAgent(
  _Surroundings surroundings, {
  required List<String> arguments,
  required Directory? accountFolder,
  required List<String> inputLines,
}) async {
  final Process process = await Process.start(
    '${Directory.current.path}/$_program',
    arguments,
    workingDirectory: surroundings.taskFolder.path,
    environment: <String, String>{
      ...surroundings.fake.environment,
      if (accountFolder != null) _accountFolderVariable: accountFolder.path,
    },
    includeParentEnvironment: false,
  );
  inputLines.forEach(process.stdin.writeln);
  await process.stdin.close();

  final String output = await process.stdout.transform(utf8.decoder).join();
  final String problems = await process.stderr.transform(utf8.decoder).join();
  return ProcessResult(process.pid, await process.exitCode, output, problems);
}

String _writePromptLine(String prompt) {
  return jsonEncode(<String, Object?>{
    'type': 'user',
    'message': <String, Object?>{'role': 'user', 'content': prompt},
  });
}

String _writeAnswerLine(String behavior) {
  return jsonEncode(<String, Object?>{
    'type': 'control_response',
    'response': <String, Object?>{
      'subtype': 'success',
      'response': <String, Object?>{'behavior': behavior},
    },
  });
}

void main() {
  test(
    'test_fake_agent_property_each_subscription_uses_its_own_account',
    () async {
      final Random random = seededRandom(8106);
      final _Surroundings surroundings = _prepareSurroundings();
      final Directory folders = surroundings.fake.home;

      for (int i = 0; i < _rounds; i += 1) {
        final Directory accountFolder = Directory('${folders.path}/$i')
          ..createSync();
        final String account = 'account-${random.nextInt(_largestNumber)}';
        final ProcessResult loggedOut = await _runFakeAgent(
          surroundings,
          arguments: const <String>['auth', 'status', '--json'],
          accountFolder: accountFolder,
          inputLines: const <String>[],
        );
        await _runFakeAgent(
          surroundings,
          arguments: const <String>['auth', 'login'],
          accountFolder: accountFolder,
          inputLines: <String>[account],
        );
        final ProcessResult loggedIn = await _runFakeAgent(
          surroundings,
          arguments: const <String>['auth', 'status', '--json'],
          accountFolder: accountFolder,
          inputLines: const <String>[],
        );
        await _runFakeAgent(
          surroundings,
          arguments: const <String>['-p', 'Do the work.'],
          accountFolder: accountFolder,
          inputLines: const <String>[],
        );

        final List<String> usedAccounts = File(
          '${surroundings.fake.records.path}/accounts.txt',
        ).readAsLinesSync();
        expect(jsonDecode('${loggedOut.stdout}'), <String, Object?>{
          'loggedIn': false,
        });
        expect(jsonDecode('${loggedIn.stdout}'), <String, Object?>{
          'loggedIn': true,
        });
        expect(usedAccounts.last, account);
      }
    },
  );

  test(
    'test_fake_agent_property_a_command_runs_only_after_it_is_allowed',
    () async {
      final Random random = seededRandom(8107);
      final _Surroundings surroundings = _prepareSurroundings();
      final String recordsPath = surroundings.fake.records.path;

      for (int i = 0; i < _rounds; i += 1) {
        final bool isAllowed = random.nextBool();
        final String traceName = 'trace-$i';
        File('$recordsPath/command.txt').writeAsStringSync('touch $traceName');
        final ProcessResult talk = await _runFakeAgent(
          surroundings,
          arguments: _conversingOptions,
          accountFolder: null,
          inputLines: <String>[
            _writePromptLine('Ask before the command'),
            _writeAnswerLine(isAllowed ? 'allow' : 'deny'),
          ],
        );

        final List<JsonObject> lines = <JsonObject>[
          for (final String line in LineSplitter.split('${talk.stdout}'))
            decodeObject(jsonDecode(line)),
        ];
        final Iterable<Object?> kinds = lines.map(
          (JsonObject line) => line['type'],
        );
        expect(talk.exitCode, 0, reason: '${talk.stderr}');
        expect(kinds, contains('control_request'));
        expect(kinds.last, 'result');
        expect(File('$recordsPath/$traceName').existsSync(), isAllowed);
      }
    },
  );

  test(
    'test_fake_agent_property_agon_says_each_planned_answer_once',
    () async {
      final Random random = seededRandom(8109);
      final _Surroundings surroundings = _prepareSurroundings();
      final File plannedAnswer = File(
        '${surroundings.fake.records.path}/agon-answer.txt',
      );

      for (int i = 0; i < _rounds; i += 1) {
        final String answer = 'answer ${random.nextInt(_largestNumber)}';
        plannedAnswer.writeAsStringSync(answer);
        final ProcessResult planned = await _runFakeAgent(
          surroundings,
          arguments: const <String>['-p', 'You are Agon'],
          accountFolder: null,
          inputLines: const <String>[],
        );
        final ProcessResult unplanned = await _runFakeAgent(
          surroundings,
          arguments: <String>['-p', '--resume', 'agon-$i', 'go on'],
          accountFolder: null,
          inputLines: const <String>[],
        );

        expect('${planned.stdout}', contains('"text":"$answer"'));
        expect('${unplanned.stdout}', isNot(contains(answer)));
        expect(plannedAnswer.existsSync(), isFalse);
      }
    },
  );

  test('test_fake_agent_property_a_screenshot_arrives_unchanged', () async {
    final Random random = seededRandom(8108);
    final _Surroundings surroundings = _prepareSurroundings();

    for (int i = 0; i < _rounds; i += 1) {
      final List<int> screenshot = List<int>.generate(
        1 + random.nextInt(4096),
        (int _) => random.nextInt(256),
      );
      File('${surroundings.fake.records.path}/screenshot.png')
          .writeAsBytesSync(screenshot);
      final ProcessResult talk = await _runFakeAgent(
        surroundings,
        arguments: const <String>['-p', 'Take a screenshot'],
        accountFolder: null,
        inputLines: const <String>[],
      );

      final String picture = base64Encode(screenshot);
      expect(talk.exitCode, 0, reason: '${talk.stderr}');
      expect(
        LineSplitter.split('${talk.stdout}').map(jsonDecode),
        everyElement(isA<JsonObject>()),
      );
      expect('${talk.stdout}', contains('"data":"$picture"'));
    }
  });
}
