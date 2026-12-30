import 'dart:ffi';
import 'dart:io';
import 'dart:math';

import 'package:agent_orchestration/features/main_window/startup/channel_presence.dart';
import 'package:agent_orchestration/features/main_window/startup/first_setup_route.dart';
import 'package:agent_orchestration/features/main_window/startup/local_node_start.dart';
import 'package:agent_orchestration/features/main_window/startup/native_library_source.dart';
import 'package:agent_orchestration/features/main_window/startup/node_app_start.dart';
import 'package:agent_orchestration/features/main_window/startup/node_startup.dart';
import 'package:agent_orchestration/features/main_window/startup/old_copy.dart';
import 'package:agent_orchestration/features/main_window/startup/startup_stage.dart';
import 'package:agent_orchestration/features/main_window/windows/window_channel.dart';
import 'package:agent_orchestration/shared/data/repository/data_of_another_device.dart';
import 'package:agent_orchestration/shared/presentation/problem_text.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:shared_preferences/shared_preferences.dart';

import '../../../real_stack/support/fake_agent_surroundings.dart';
import '../../../shared/bridge/native/support/bundled_node_library.dart';
import '../../../support/random_inputs.dart';

const int _startIterations = 3;
const int _mostLooks = 3;
const Duration _stageCheckInterval = Duration(milliseconds: 20);
const String _setAsideFolderStart = 'from-another-device-';
const List<String> _foreignFileNames = <String>[
  'account.json',
  'device-identity.sealed',
  'hardware-key.handle',
];
const Timeout _startTimeout = Timeout(Duration(minutes: 3));
const MethodChannel _presenceChannel = MethodChannel(
  runnerPresenceChannelName,
);
const MethodChannel _supportFolderChannel = MethodChannel(
  'plugins.flutter.io/path_provider',
);

Future<StartupStage> _waitUntilSettled(NodeStartup startup) async {
  while (startup.stage is StartupWaiting) {
    await Future<void>.delayed(_stageCheckInterval);
  }
  return startup.stage;
}

Future<StartedApp> _waitUntilStarted(NodeStartup startup) async {
  final StartupStage stage = await _waitUntilSettled(startup);
  if (stage is StartupFailed) {
    fail('the node did not start: ${stage.problem}');
  }
  return (stage as StartupFinished).started;
}

Future<void> _expectNoRunningNode(Future<Object?> asking) {
  return expectLater(
    asking,
    throwsA(
      isA<Object>().having(
        (Object problem) => problem.toString(),
        'problem',
        contains(notStartedMessagePrefix),
      ),
    ),
  );
}

NodeStartup _buildNodeStartup() {
  return NodeStartup(
    startApp: startNodeApp,
    startAppAsNewDevice: startNodeAppAsNewDevice,
    startAppOnOldCopy: startNodeAppOnOldCopy,
    startAppSettingDataAside: startNodeAppSettingDataAside,
    startAppOnRunningNode: startNodeAppOnRunningNode,
    findOldCopy: findNodeOldCopy,
    openNetworkReach: openNodeNetworkReach,
  );
}

Map<String, String> _leaveForeignFiles(Directory nodeFolder, Random random) {
  nodeFolder.createSync(recursive: true);
  final Map<String, String> foreignFiles = <String, String>{};
  for (final String fileName in _foreignFileNames) {
    final String content = randomWordPhrase(random);
    File('${nodeFolder.path}/$fileName').writeAsStringSync(content);
    foreignFiles[fileName] = content;
  }
  return foreignFiles;
}

List<Directory> _listFoldersSetAside(Directory nodeFolder) {
  return nodeFolder
      .listSync()
      .whereType<Directory>()
      .where((Directory folder) => folder.path.contains(_setAsideFolderStart))
      .toList();
}

String? _readStartSkipReason() {
  final String? missingLibrary = readBundledLibrarySkipReason();
  if (missingLibrary != null || !Platform.isLinux) {
    return missingLibrary;
  }
  final String searchPath = Platform.environment['LD_LIBRARY_PATH'] ?? '';
  final bool isFound = searchPath
      .split(':')
      .any(
        (String folder) => File('$folder/$sharedObjectFileName').existsSync(),
      );
  return isFound
      ? null
      : 'the app finds its library only with LD_LIBRARY_PATH=linux/native';
}

void main() {
  final String? startSkipReason = _readStartSkipReason();
  final TestDefaultBinaryMessenger messenger =
      TestWidgetsFlutterBinding.ensureInitialized().defaultBinaryMessenger;
  final List<String> presenceCalls = <String>[];
  late Directory supportFolder;

  setUp(() {
    supportFolder = Directory.systemTemp.createTempSync('local_node_start_');
    enterFakeAgentSurroundings(FakeAgentSurroundings.prepareIn(supportFolder));
    presenceCalls.clear();
    messenger.setMockMethodCallHandler(
      _supportFolderChannel,
      (MethodCall _) async => supportFolder.path,
    );
    messenger.setMockMethodCallHandler(
      _presenceChannel,
      (MethodCall call) async => presenceCalls.add(call.method),
    );
    messenger.setMockMethodCallHandler(
      windowChannel,
      (MethodCall _) async => null,
    );
    SharedPreferences.setMockInitialValues(<String, Object>{});
  });

  tearDown(() {
    messenger.setMockMethodCallHandler(_supportFolderChannel, null);
    messenger.setMockMethodCallHandler(_presenceChannel, null);
    messenger.setMockMethodCallHandler(windowChannel, null);
    debugDefaultTargetPlatformOverride = null;
    supportFolder.deleteSync(recursive: true);
  });

  test(
    'test_start_node_app_property_a_device_without_an_account_opens_setup',
    () async {
      DynamicLibrary.open(bundledLibraryPath());
      for (int i = 0; i < _startIterations; i += 1) {
        debugDefaultTargetPlatformOverride = TargetPlatform.macOS;
        presenceCalls.clear();
        final NodeStartup startup = _buildNodeStartup();

        startup.start();
        final StartedApp firstStart = await _waitUntilStarted(startup);
        expect(presenceCalls, isEmpty);
        startup.setUpAgain();
        final StartedApp secondStart = await _waitUntilStarted(startup);

        for (final StartedApp started in <StartedApp>[
          firstStart,
          secondStart,
        ]) {
          expect(
            started.navigation.currentRoute,
            chooseFirstSetupRoute(defaultTargetPlatform),
          );
        }
        expect(presenceCalls, <String>[
          leaveTrayMethod,
          unregisterLoginItemMethod,
        ]);
        await startup.stopBeforeExit();
      }
    },
    skip: startSkipReason,
    timeout: _startTimeout,
  );

  test(
    'test_start_node_app_setting_data_aside_property_moves_only_foreign_data',
    () async {
      DynamicLibrary.open(bundledLibraryPath());
      final Random random = seededRandom(95234);

      for (int i = 0; i < _startIterations; i += 1) {
        debugDefaultTargetPlatformOverride = TargetPlatform.macOS;
        presenceCalls.clear();
        final Directory deviceFolder = Directory('${supportFolder.path}/$i');
        final Directory nodeFolder = Directory('${deviceFolder.path}/node');
        final Map<String, String> foreignFiles = _leaveForeignFiles(
          nodeFolder,
          random,
        );
        messenger.setMockMethodCallHandler(
          _supportFolderChannel,
          (MethodCall _) async => deviceFolder.path,
        );
        final NodeStartup startup = _buildNodeStartup();

        startup.start();
        final StartupStage refused = await _waitUntilSettled(startup);
        expect((refused as StartupFailed).problem, isA<DataOfAnotherDevice>());
        expect(_listFoldersSetAside(nodeFolder), isEmpty);

        final int pressCount = 1 + random.nextInt(_mostLooks);
        for (int press = 0; press < pressCount; press += 1) {
          startup.setOtherDeviceDataAside();
          await _waitUntilStarted(startup);
        }

        final Directory setAside = _listFoldersSetAside(nodeFolder).single;
        for (final MapEntry<String, String> foreignFile
            in foreignFiles.entries) {
          final File kept = File('${setAside.path}/${foreignFile.key}');
          expect(kept.readAsStringSync(), foreignFile.value);
        }
        expect(presenceCalls, hasLength(2 * pressCount));
        await startup.stopBeforeExit();
      }
    },
    skip: startSkipReason,
    timeout: _startTimeout,
  );

  test(
    'test_find_node_old_copy_property_no_look_starts_the_node_anew',
    () async {
      DynamicLibrary.open(bundledLibraryPath());
      final Random random = seededRandom(95233);

      for (int i = 0; i < _startIterations; i += 1) {
        final NodeStartup startup = _buildNodeStartup();
        startup.start();
        await _waitUntilStarted(startup);
        final int lookCount = 1 + random.nextInt(_mostLooks);

        for (int look = 0; look < lookCount; look += 1) {
          final OldCopyFinding finding = await findNodeOldCopy();
          expect(finding.oldCopy, isNull);
          expect(finding.isServerBack, isFalse);
        }
        final StartedApp openedAgain = await startNodeAppOnRunningNode();
        expect(
          openedAgain.navigation.currentRoute,
          chooseFirstSetupRoute(defaultTargetPlatform),
        );
        await startup.stopBeforeExit();

        for (int look = 0; look < lookCount; look += 1) {
          await _expectNoRunningNode(findNodeOldCopy());
        }
        await _expectNoRunningNode(startNodeAppOnOldCopy());
        await _expectNoRunningNode(startNodeAppOnRunningNode());
      }
    },
    skip: startSkipReason,
    timeout: _startTimeout,
  );

  test(
    'test_start_node_app_property_an_unusable_folder_explains_itself',
    () async {
      DynamicLibrary.open(bundledLibraryPath());
      final Random random = seededRandom(95232);

      for (int i = 0; i < _startIterations; i += 1) {
        final File blockingFile = File('${supportFolder.path}/blocking-$i')
          ..writeAsStringSync(randomText(random));
        messenger.setMockMethodCallHandler(
          _supportFolderChannel,
          (MethodCall _) async => blockingFile.path,
        );
        final NodeStartup startup = _buildNodeStartup();

        startup.start();
        final StartupStage stage = await _waitUntilSettled(startup);

        expect(stage, isA<StartupFailed>());
        expect(
          describeProblemForPeople((stage as StartupFailed).problem),
          isNotNull,
        );
      }
    },
    skip: startSkipReason,
    timeout: _startTimeout,
  );
}
