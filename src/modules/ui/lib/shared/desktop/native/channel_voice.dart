import 'package:agent_orchestration/shared/desktop/native/native_call.dart';
import 'package:agent_orchestration/shared/desktop/voice.dart';
import 'package:flutter/services.dart';

const String _heardMethod = 'heard';
const String _failedMethod = 'failed';

final class ChannelVoice implements Voice {
  const ChannelVoice({required this.channel});

  final MethodChannel channel;

  @override
  Future<void> startListening({
    required ValueChanged<String> onHeard,
    required ValueChanged<String> onFailed,
  }) {
    channel.setMethodCallHandler((MethodCall call) async {
      final String text = call.arguments as String;
      switch (call.method) {
        case _heardMethod:
          onHeard(text);
        case _failedMethod:
          onFailed(text);
        default:
          throw MissingPluginException('No voice message ${call.method}');
      }
    });
    return callNativeSide<void>(channel, 'startListening');
  }

  @override
  Future<void> stopListening() {
    channel.setMethodCallHandler(null);
    return callNativeSide<void>(channel, 'stopListening');
  }
}
