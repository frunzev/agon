import 'package:agent_orchestration/features/main_window/windows/app_window_page.dart';
import 'package:agent_orchestration/features/main_window/windows/native_windows.dart';

final class OpenAppWindow {
  const OpenAppWindow({required this.page, required this.nativeWindow});

  final AppWindowPage page;
  final NativeWindow nativeWindow;
}
