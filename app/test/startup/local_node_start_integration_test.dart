import 'dart:ffi';
import 'dart:io';
import 'dart:math';

import 'package:agent_orchestration/background/channel_presence.dart';
import 'package:agent_orchestration/data/models/device.dart';
import 'package:agent_orchestration/presentation/problem_text.dart';
import 'package:agent_orchestration/startup/app_startup_choice.dart';
import 'package:agent_orchestration/startup/first_setup_route.dart';
import 'package:agent_orchestration/startup/node_app_start.dart';
import 'package:agent_orchestration/startup/node_startup.dart';
import 'package:agent_orchestration/startup/startup_stage.dart';
import 'package:agent_orchestration/storage.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:shared_preferences/shared_preferences.dart';

import '../bridge/native/support/bundled_node_library.dart';
import '../support/random_inputs.dart';

const int _startIterations = 3;
const Duration _stageCheckInterval = Duration(milliseconds: 20);
const String _realNodeAppData = 'node';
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

void main() {
  final TestDefaultBinaryMessenger messenger =
      TestWidgetsFlutterBinding.ensureInitialized().defaultBinaryMessenger;
  const SharedPreferencesDeviceRoleStore roleStore =
      SharedPreferencesDeviceRoleStore();
  final List<String> presenceCalls = <String>[];
  late Directory supportFolder;

  setUp(() {
    supportFolder = Directory.systemTemp.createTempSync('local_node_start_');
    presenceCalls.clear();
    messenger.setMockMethodCallHandler(
      _supportFolderChannel,
      (MethodCall _) async => supportFolder.path,
    );
    messenger.setMockMethodCallHandler(
      _presenceChannel,
      (MethodCall call) async => presenceCalls.add(call.method),
    );
    SharedPreferences.setMockInitialValues(<String, Object>{});
  });

  tearDown(() {
    messenger.setMockMethodCallHandler(_supportFolderChannel, null);
    messenger.setMockMethodCallHandler(_presenceChannel, null);
    debugDefaultTargetPlatformOverride = null;
    supportFolder.deleteSync(recursive: true);
  });

  test(
    'test_choose_startup_property_a_device_without_an_account_opens_setup',
    () async {
      DynamicLibrary.open(bundledLibraryPath());
      final Random random = seededRandom(95231);

      for (int i = 0; i < _startIterations; i += 1) {
        final DeviceRole role = pickOne(random, DeviceRole.values);
        debugDefaultTargetPlatformOverride = TargetPlatform.macOS;
        presenceCalls.clear();
        await roleStore.rememberRole(role);
        final NodeStartup startup = chooseStartup(
          appDataChoice: _realNodeAppData,
        );

        startup.start();
        final StartedApp firstStart = await _waitUntilStarted(startup);
        expect(await roleStore.readRememberedRole(), role);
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
        expect(await roleStore.readRememberedRole(), isNull);
        expect(presenceCalls, <String>[
          leaveTrayMethod,
          unregisterLoginItemMethod,
        ]);
        await startup.stopBeforeExit();
      }
    },
    skip: readBundledLibrarySkipReason(),
    timeout: _startTimeout,
  );

  test(
    'test_choose_startup_property_an_unusable_folder_explains_itself',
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
        final NodeStartup startup = chooseStartup(
          appDataChoice: _realNodeAppData,
        );

        startup.start();
        final StartupStage stage = await _waitUntilSettled(startup);

        expect(stage, isA<StartupFailed>());
        expect(
          describeProblemForPeople((stage as StartupFailed).problem),
          isNotNull,
        );
      }
    },
    skip: readBundledLibrarySkipReason(),
    timeout: _startTimeout,
  );
}
