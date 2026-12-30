import 'package:agent_orchestration/features/main_window/windows/app_window_page.dart';
import 'package:agent_orchestration/features/main_window/windows/native_windows.dart';
import 'package:agent_orchestration/features/main_window/windows/open_app_window.dart';
import 'package:agent_orchestration/features/main_window/windows/run_window_opener.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:agent_orchestration/shared/product_name.dart';
import 'package:agent_orchestration/shared/theme/layout_size.dart';
import 'package:flutter/widgets.dart';

const NativeWindowShape mainWindowShape = NativeWindowShape(
  title: productName,
  size: Size(1280, 800),
  smallestSize: Size(LayoutSize.mediumMinimumWidth, 480),
);
const NativeWindowShape agonPopupShape = NativeWindowShape(
  title: productName,
  size: Size(440, 640),
  smallestSize: Size(380, 600),
);
const Size runWindowSize = Size(480, 720);
const Size smallestRunWindowSize = Size(360, 420);

final class AppWindowList extends ChangeNotifier implements RunWindowOpener {
  AppWindowList({required NativeWindows nativeWindows})
    : _nativeWindows = nativeWindows;

  final NativeWindows _nativeWindows;
  late final AppNavigation _popupNavigation = AppNavigation(
    initialRoute: const SectionRoute(AppSection.tasks),
  );
  List<OpenAppWindow> _windows = const <OpenAppWindow>[];

  List<OpenAppWindow> get windows => _windows;

  void openStartingWindow() {
    _open(page: const StartingWindowPage(), shape: mainWindowShape);
  }

  void openSectionWindow() {
    final AppNavigation navigation = AppNavigation(
      initialRoute: const SectionRoute(AppSection.tasks),
    );
    _open(page: SectionWindowPage(navigation), shape: mainWindowShape);
  }

  @override
  void openRunWindow({required RunId runId, required String title}) {
    final OpenAppWindow? openedRunWindow = _findRunWindow(runId);
    if (openedRunWindow != null) {
      openedRunWindow.nativeWindow.bringToFront();
      return;
    }

    final NativeWindowShape shape = NativeWindowShape(
      title: title,
      size: runWindowSize,
      smallestSize: smallestRunWindowSize,
    );
    final AppNavigation navigation = AppNavigation.limitedToRunPages(
      runId: runId,
    );
    _open(page: RunWindowPage(navigation), shape: shape);
  }

  @override
  void openAgonWindow(RunId runId) {
    final AppNavigation navigation = AppNavigation(
      initialRoute: TaskRunRoute(runId),
    )..askAgon();
    _open(page: SectionWindowPage(navigation), shape: mainWindowShape);
  }

  void openAgonPopup() {
    final OpenAppWindow? openedPopup = _findWindow<AgonPopupPage>();
    if (openedPopup != null) {
      openedPopup.nativeWindow.bringToFront();
      return;
    }

    _open(page: AgonPopupPage(_popupNavigation), shape: agonPopupShape);
    _windows.last.nativeWindow.showAsPopup();
  }

  void closeAgonPopup() {
    _findWindow<AgonPopupPage>()?.nativeWindow.close();
  }

  void toggleAgonPopup() {
    if (_findWindow<AgonPopupPage>() == null) {
      openAgonPopup();
    } else {
      closeAgonPopup();
    }
  }

  void showStartingWindow() {
    final OpenAppWindow? startingWindow = _findWindow<StartingWindowPage>();
    if (startingWindow == null) {
      openStartingWindow();
    } else {
      startingWindow.nativeWindow.bringToFront();
    }
  }

  void reopen() {
    for (final OpenAppWindow window in _windows) {
      if (window.page is! AgonPopupPage) {
        window.nativeWindow.bringToFront();
        return;
      }
    }
    openStartingWindow();
  }

  OpenAppWindow? _findWindow<SoughtPage extends AppWindowPage>() {
    for (final OpenAppWindow window in _windows) {
      if (window.page is SoughtPage) {
        return window;
      }
    }
    return null;
  }

  OpenAppWindow? _findRunWindow(RunId runId) {
    final TaskRunRoute runRoute = TaskRunRoute(runId);

    for (final OpenAppWindow window in _windows) {
      final AppWindowPage page = window.page;
      if (page is RunWindowPage && page.navigation.routes.contains(runRoute)) {
        return window;
      }
    }

    return null;
  }

  void _open({required AppWindowPage page, required NativeWindowShape shape}) {
    final NativeWindow nativeWindow = _nativeWindows.openWindow(
      shape: shape,
      onClosed: _forget,
    );
    final OpenAppWindow opened = OpenAppWindow(
      page: page,
      nativeWindow: nativeWindow,
    );

    _windows = List<OpenAppWindow>.unmodifiable(<OpenAppWindow>[
      ..._windows,
      opened,
    ]);
    notifyListeners();
  }

  void _forget(NativeWindow closedWindow) {
    _windows = List<OpenAppWindow>.unmodifiable(<OpenAppWindow>[
      for (final OpenAppWindow window in _windows)
        if (!identical(window.nativeWindow, closedWindow)) window,
    ]);
    notifyListeners();
  }
}
