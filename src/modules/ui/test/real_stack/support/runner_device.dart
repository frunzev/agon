import 'dart:io';

import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../shared/bridge/support/local_orchestration_server.dart';
import 'fake_agent_surroundings.dart';
import 'runner_node_process.dart';
import 'stack_folders.dart';

const String localRepositoryAddress = 'local.test/acme/app';
const String releaseFileName = 'release';
const String resumedFileName = 'resumed.txt';
const String _runnerLabel = 'mac';
const String _runnerRole = 'runner';
const String _approvedState = 'approved';
const String _taskBranchPattern = 'task/*';

final class RunnerDevice {
  RunnerDevice._({
    required this.deviceName,
    required this.node,
    required this.recordsDirectory,
    required this.originDirectory,
  });

  final String deviceName;
  final RunnerNodeProcess node;
  final Directory recordsDirectory;
  final Directory originDirectory;

  static Future<RunnerDevice> start({
    required Directory workingDirectory,
    required String deviceName,
  }) async {
    final FakeAgentSurroundings surroundings = FakeAgentSurroundings.prepareIn(
      workingDirectory,
    );
    final Directory originRoot = Directory('${workingDirectory.path}/origin')
      ..createSync();
    final Directory origin = await _createLocalOrigin(originRoot);
    final int appServerPort = await findFreePort();

    final RunnerNodeProcess node = await RunnerNodeProcess.start(
      configuration: <String, Object?>{
        'data_directory': '${workingDirectory.path}/runner',
        'machine_identity': <String, Object?>{'named': deviceName},
        'identity_store': 'hardware_or_file',
        'app_server_port': appServerPort,
        'runner_claim_seconds': 1,
        'runner': <String, Object?>{
          'labels': <String>[_runnerLabel],
          'slot_capacity': 1,
          'sandbox': <String, Object?>{'kind': 'local_process'},
          'clone_url_template': 'file://${originRoot.path}/{address}',
        },
      },
      surroundings: surroundings,
    );
    addTearDown(node.stop);
    return RunnerDevice._(
      deviceName: deviceName,
      node: node,
      recordsDirectory: surroundings.records,
      originDirectory: origin,
    );
  }

  Future<void> joinWithCode({
    required String serverAddress,
    required String code,
  }) async {
    await node.run(<String, Object?>{
      'command': 'join_with_code',
      'server_address': serverAddress,
      'code': code,
      'device_name': deviceName,
      'role': _runnerRole,
    });
  }

  Future<List<String>> readJoinWords() async {
    final Object? status = await node.run(<String, Object?>{
      'command': 'join_status',
    });
    return readListField(
      decodeObject(status),
      'fingerprint_words',
      decodeText,
    );
  }

  Future<void> confirmJoinWords(List<String> words) async {
    await node.run(<String, Object?>{
      'command': 'confirm_join_words',
      'fingerprint_words': words,
    });
  }

  Future<bool> confirmShownJoinWords() async {
    final List<String> words = await readJoinWords();
    if (words.isEmpty) {
      return false;
    }
    await confirmJoinWords(words);
    return true;
  }

  Future<String?> readJoinProblem({
    required String serverAddress,
    required String code,
  }) {
    return node.readProblem(<String, Object?>{
      'command': 'join_with_code',
      'server_address': serverAddress,
      'code': code,
      'device_name': deviceName,
      'role': _runnerRole,
    });
  }

  Future<String> readJoinState() async {
    final Object? status = await node.run(<String, Object?>{
      'command': 'join_status',
    });
    return await readField(decodeObject(status), 'state', decodeText);
  }

  Future<bool> isApproved() async {
    return await readJoinState() == _approvedState;
  }

  Future<String?> readDeviceListRefusal() {
    return node.readProblem(<String, Object?>{'command': 'list_devices'});
  }

  void releaseAgent() {
    File('${recordsDirectory.path}/$releaseFileName').writeAsStringSync('');
  }

  bool hasRecord(String fileName) {
    return File('${recordsDirectory.path}/$fileName').existsSync();
  }

  String readRecord(String fileName) {
    return File('${recordsDirectory.path}/$fileName').readAsStringSync();
  }

  Future<List<String>> listPushedTaskBranches() async {
    final String branches = await runTestGit(originDirectory, <String>[
      'branch',
      '--list',
      _taskBranchPattern,
    ]);
    return <String>[
      for (final String line in branches.split('\n'))
        if (line.trim().isNotEmpty) line.trim(),
    ];
  }
}

Future<Directory> _createLocalOrigin(Directory originRoot) async {
  final Directory seed = Directory('${originRoot.path}/seed')..createSync();
  await runTestGit(seed, <String>['init', '--quiet', '--initial-branch=main']);
  File('${seed.path}/README.md').writeAsStringSync('hello\n');
  await runTestGit(seed, <String>['add', '--all']);
  await runTestGit(seed, <String>['commit', '--quiet', '--message', 'Start']);

  final Directory origin = Directory(
    '${originRoot.path}/$localRepositoryAddress',
  );
  origin.parent.createSync(recursive: true);
  await runTestGit(originRoot, <String>[
    'clone',
    '--quiet',
    '--bare',
    seed.path,
    origin.path,
  ]);
  return origin;
}
