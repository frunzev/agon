import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';

final class ScriptedNativeSide {
  ScriptedNativeSide(this.channel);

  final MethodChannel channel;
  final List<MethodCall> calls = <MethodCall>[];
  Object? reply;
  PlatformException? failure;

  TestDefaultBinaryMessenger get _messenger =>
      TestDefaultBinaryMessengerBinding.instance.defaultBinaryMessenger;

  void listen() {
    _messenger.setMockMethodCallHandler(channel, _answer);
    addTearDown(() => _messenger.setMockMethodCallHandler(channel, null));
  }

  Future<void> callApp(String method, [Object? arguments]) {
    return _messenger.handlePlatformMessage(
      channel.name,
      channel.codec.encodeMethodCall(MethodCall(method, arguments)),
      null,
    );
  }

  Future<Object?> _answer(MethodCall call) async {
    calls.add(call);
    final PlatformException? scriptedFailure = failure;
    if (scriptedFailure != null) {
      throw scriptedFailure;
    }
    return reply;
  }
}
