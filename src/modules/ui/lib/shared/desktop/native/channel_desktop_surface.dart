import 'package:agent_orchestration/shared/desktop/agon_pictures.dart';
import 'package:agent_orchestration/shared/desktop/desktop_surface.dart';
import 'package:agent_orchestration/shared/desktop/native/native_call.dart';
import 'package:flutter/services.dart';

const String _roundButtonPressedMethod = 'roundButtonPressed';

final class ChannelDesktopSurface implements DesktopSurface {
  const ChannelDesktopSurface({required this.channel});

  final MethodChannel channel;

  @override
  void listenToRoundButton(VoidCallback onPressed) {
    channel.setMethodCallHandler((MethodCall call) async {
      if (call.method != _roundButtonPressedMethod) {
        throw MissingPluginException('No desktop message ${call.method}');
      }
      onPressed();
    });
  }

  @override
  Future<void> showRoundButton(AgonPictures pictures) {
    return callNativeSide<void>(channel, 'showRoundButton', <String, Object>{
      'button': pictures.roundButton,
      'cursor': pictures.cursor,
    });
  }

  @override
  Future<void> hideRoundButton() {
    return callNativeSide<void>(channel, 'hideRoundButton');
  }

  @override
  Future<void> askForAccess() {
    return callNativeSide<void>(channel, 'askForAccess');
  }
}
