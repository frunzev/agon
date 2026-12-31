import 'package:agent_orchestration/app.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_chat_view.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_popup_screen.dart';
import 'package:agent_orchestration/features/main_window/menu/problem_messenger.dart';
import 'package:agent_orchestration/features/main_window/startup/node_app_start.dart';
import 'package:agent_orchestration/features/main_window/startup/node_startup.dart';
import 'package:agent_orchestration/features/main_window/windows/agon_round_button.dart';
import 'package:agent_orchestration/features/main_window/windows/app_window_list.dart';
import 'package:agent_orchestration/features/main_window/windows/app_window_page.dart';
import 'package:agent_orchestration/features/main_window/windows/app_windows_host.dart';
import 'package:agent_orchestration/features/main_window/windows/open_app_window.dart';
import 'package:agent_orchestration/shared/chat/file_chips.dart';
import 'package:agent_orchestration/shared/chat/message_files.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/attached_file.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:file_selector_platform_interface/file_selector_platform_interface.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../../shared/desktop/support/desktop_rig.dart';
import '../../../../shared/desktop/support/pretend_voice.dart';
import '../../../../shared/desktop/support/recording_desktop_surface.dart';
import '../../../../support/app_harness.dart';
import '../../../../support/attached_file_samples.dart';
import '../../../../support/chat_composer_harness.dart';
import '../../../../support/fakes.dart';
import '../../../../support/gallery_startup.dart';
import '../../../../support/recording_native_windows.dart';
import '../../../../support/scripted_agon.dart';
import '../../../../support/unsandboxed_dependencies.dart';
import '../../../../support/widget_harness.dart';

const Size _twoWindowsSize = Size(desktopWidth * 2, desktopHeight);
const Duration _drawingTime = Duration(milliseconds: 5);
const int _drawingRounds = 8;

Finder findInAgonChat(Finder window, String message) {
  return find.descendant(
    of: find.descendant(of: window, matching: find.byType(AgonChatView)),
    matching: find.text(message),
  );
}

Future<DesktopWindows> openWindowsWithPopup(WidgetTester tester) async {
  final DesktopWindows windows = DesktopWindows(
    tester: tester,
    rig: await DesktopRig.openAllowed(),
  );
  await windows.open();
  await windows.openPopup();
  return windows;
}

final class DesktopWindows {
  DesktopWindows({
    required this.tester,
    required this.rig,
    AppDependencies? shared,
  }) : _shared = shared ?? turnSandboxOffIn(buildGalleryDependencies());

  final WidgetTester tester;
  final DesktopRig? rig;
  final AppDependencies _shared;
  final ScriptedAgon agon = ScriptedAgon();
  final PretendVoice voice = PretendVoice();
  final RecordingDesktopSurface surface = RecordingDesktopSurface();
  final RecordingNativeWindows nativeWindows = RecordingNativeWindows();
  late final AppWindowList windowList = AppWindowList(
    nativeWindows: nativeWindows,
  );
  late final AppDependencies dependencies = replaceRepositories(
    agon.joinTo(_shared),
    desktopGate: rig?.gate,
    voice: voice,
  );
  final AppNavigation navigation = AppNavigation(
    initialRoute: const SectionRoute(AppSection.tasks),
  );
  late final NodeStartup startup = NodeStartup(
    startApp: _start,
    startAppAsNewDevice: _start,
    startAppOnOldCopy: _start,
    startAppSettingDataAside: _start,
    startAppOnRunningNode: _start,
    findOldCopy: findNoOldCopy,
    openNetworkReach: openGalleryNetworkReach,
  );

  Finder get popup => find.byType(AgonPopupScreen);

  Finder get mainWindow => find.byType(AgentOrchestrationApp);

  Future<void> open() async {
    await tester.pumpWidget(const SizedBox.shrink());
    useViewSize(tester, _twoWindowsSize);
    final AgonRoundButton roundButton = AgonRoundButton(
      startup: startup,
      surface: surface,
      windowList: windowList,
    )..start();
    addTearDown(() => tester.binding.removeObserver(roundButton));
    startup.start();
    windowList.openStartingWindow();
    await tester.pumpWidget(
      AppWindowsHost(
        windowList: windowList,
        nativeWindows: nativeWindows,
        startup: startup,
        problemMessenger: ProblemMessenger(),
        onFullAppChosen: windowList.showStartingWindow,
      ),
    );
    await settle();
    await closeShownNotices(tester);
  }

  Future<void> settle() async {
    for (int round = 0; round < _drawingRounds; round += 1) {
      await tester.runAsync(() => Future<void>.delayed(_drawingTime));
      await tester.pump();
    }
    await pumpFrames(tester);
  }

  Future<void> closeMainWindow() async {
    final OpenAppWindow main = windowList.windows.firstWhere(
      (OpenAppWindow window) => window.page is StartingWindowPage,
    );
    (main.nativeWindow as RecordingNativeWindow).closeByPerson();
    await pumpFrames(tester);
  }

  Future<void> openPopup() async {
    windowList.openAgonPopup();
    await pumpFrames(tester);
  }

  Future<void> closePopup() async {
    windowList.closeAgonPopup();
    await pumpFrames(tester);
  }

  Future<void> addPopupFiles(List<String> names) async {
    FileSelectorPlatform.instance = ScriptedFileSelector(names);
    await tester.tap(
      find.descendant(of: popup, matching: find.byTooltip(addFileLabel)),
    );
    await pumpFrames(tester);
  }

  List<String> listPopupFiles() {
    final Iterable<FileChips> shownChips = tester.widgetList<FileChips>(
      find.descendant(of: popup, matching: find.byType(FileChips)),
    );
    return <String>[
      for (final FileChips chips in shownChips)
        for (final AttachedFile file in chips.files) file.name,
    ];
  }

  Future<void> writeIn(Finder window, String message) async {
    await tester.enterText(
      find.descendant(of: window, matching: findComposerField()),
      message,
    );
    await tester.pump();
    await tester.tap(find.descendant(of: window, matching: findSendButton()));
    await pumpFrames(tester);
  }

  Future<StartedApp> _start() async {
    return StartedApp(
      dependencies: dependencies,
      navigation: navigation,
      runningNode: null,
    );
  }
}
