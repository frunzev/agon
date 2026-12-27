import 'package:flutter/services.dart';

import 'package:agent_orchestration/desktop/computer.dart';
import 'package:agent_orchestration/desktop/desktop_surface.dart';
import 'package:agent_orchestration/desktop/native/channel_computer.dart';
import 'package:agent_orchestration/desktop/native/channel_desktop_surface.dart';
import 'package:agent_orchestration/desktop/native/channel_voice.dart';
import 'package:agent_orchestration/desktop/voice.dart';

const ChannelComputer _computer = ChannelComputer(
  channel: MethodChannel('agent_orchestration/computer'),
);
const ChannelDesktopSurface _desktopSurface = ChannelDesktopSurface(
  channel: MethodChannel('agent_orchestration/desktop_surface'),
);
const ChannelVoice _voice = ChannelVoice(
  channel: MethodChannel('agent_orchestration/voice'),
);

Computer? findPlatformComputer(TargetPlatform platform) {
  return _canBeControlled(platform) ? _computer : null;
}

DesktopSurface? findPlatformDesktopSurface(TargetPlatform platform) {
  return _canBeControlled(platform) ? _desktopSurface : null;
}

Voice? findPlatformVoice(TargetPlatform platform) {
  return platform == TargetPlatform.macOS ? _voice : null;
}

bool _canBeControlled(TargetPlatform platform) {
  return platform == TargetPlatform.macOS || platform == TargetPlatform.linux;
}
