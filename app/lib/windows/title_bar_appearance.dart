import 'dart:async';

import 'package:agent_orchestration/data/appearance_setting.dart';
import 'package:agent_orchestration/windows/window_channel.dart';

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
