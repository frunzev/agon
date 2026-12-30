import 'dart:async';

import 'package:agent_orchestration/features/main_window/windows/window_channel.dart';
import 'package:agent_orchestration/shared/data/appearance_setting.dart';

const String showAppearanceMethod = 'showAppearance';

final class TitleBarAppearance {
  const TitleBarAppearance(this._setting);

  final AppearanceSetting _setting;

  void start() {
    _setting.addListener(_showAppearance);
    _showAppearance();
  }

  void _showAppearance() {
    unawaited(
      windowChannel.invokeMethod<void>(
        showAppearanceMethod,
        _setting.appearance.wireName,
      ),
    );
  }
}
