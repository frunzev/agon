import 'package:agent_orchestration/features/main_window/startup/channel_system_notifications.dart';
import 'package:agent_orchestration/shared/background/system_notifications.dart';
import 'package:flutter/services.dart';

final ChannelSystemNotifications _channelSystemNotifications =
    ChannelSystemNotifications(
      channel: const MethodChannel(systemNotificationsChannelName),
    );

SystemNotifications? findPlatformSystemNotifications(TargetPlatform platform) {
  switch (platform) {
    case TargetPlatform.macOS:
      return _channelSystemNotifications;
    case TargetPlatform.linux:
    case TargetPlatform.windows:
    case TargetPlatform.iOS:
    case TargetPlatform.android:
    case TargetPlatform.fuchsia:
      return null;
  }
}
