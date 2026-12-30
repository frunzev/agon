import 'package:agent_orchestration/features/main_window/menu/app_shell.dart';
import 'package:agent_orchestration/features/main_window/menu/problem_messenger.dart';
import 'package:agent_orchestration/features/main_window/startup/node_app_start.dart';
import 'package:agent_orchestration/features/main_window/startup/node_startup.dart';
import 'package:agent_orchestration/features/main_window/windows/app_window_list.dart';
import 'package:agent_orchestration/features/main_window/windows/app_windows_host.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import 'app_harness.dart';
import 'fakes.dart';
import 'gallery_startup.dart';
import 'recording_native_windows.dart';
import 'widget_harness.dart';

const Size _twoWindowsSize = Size(desktopWidth * 2, desktopHeight);

final class HostedWindows {
  HostedWindows({required this.dependencies})
    : nativeWindows = RecordingNativeWindows() {
    windowList = AppWindowList(nativeWindows: nativeWindows);
    startup = NodeStartup(
      startApp: _startWithSharedDependencies,
      startAppAsNewDevice: _startWithSharedDependencies,
      startAppOnOldCopy: _startWithSharedDependencies,
      startAppSettingDataAside: _startWithSharedDependencies,
      startAppOnRunningNode: _startWithSharedDependencies,
      findOldCopy: findNoOldCopy,
      openNetworkReach: openGalleryNetworkReach,
    );
  }

  final AppDependencies dependencies;
  final RecordingNativeWindows nativeWindows;
  final ProblemMessenger problemMessenger = ProblemMessenger();
  late final AppWindowList windowList;
  late final NodeStartup startup;
  int startCount = 0;

  Future<StartedApp> _startWithSharedDependencies() async {
    startCount += 1;
    return StartedApp(
      dependencies: dependencies,
      navigation: AppNavigation(
        initialRoute: const SectionRoute(AppSection.tasks),
      ),
      runningNode: null,
    );
  }

  Widget buildHost() {
    return AppWindowsHost(
      windowList: windowList,
      nativeWindows: nativeWindows,
      startup: startup,
      problemMessenger: problemMessenger,
      onFullAppChosen: windowList.showStartingWindow,
    );
  }
}

Future<HostedWindows> pumpHostedWindows(WidgetTester tester) {
  return pumpWindowsOver(tester, buildGalleryDependencies());
}

Future<HostedWindows> pumpWindowsOver(
  WidgetTester tester,
  AppDependencies dependencies,
) async {
  final HostedWindows hosted = HostedWindows(dependencies: dependencies);
  useViewSize(tester, _twoWindowsSize);
  hosted.startup.start();
  hosted.windowList.openStartingWindow();
  await tester.pumpWidget(hosted.buildHost());
  await pumpFrames(tester);
  return hosted;
}

List<AppNavigation> listWindowNavigations(WidgetTester tester) {
  return <AppNavigation>[
    for (final AppShell shell in tester.widgetList<AppShell>(
      find.byType(AppShell),
    ))
      shell.navigation,
  ];
}
