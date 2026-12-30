import 'package:agent_orchestration/shared/desktop/computer.dart';
import 'package:agent_orchestration/shared/desktop/native/native_call.dart';
import 'package:agent_orchestration/shared/desktop/screen_element.dart';
import 'package:agent_orchestration/shared/desktop/screen_point.dart';
import 'package:flutter/services.dart';

final class ChannelComputer implements Computer {
  const ChannelComputer({required this.channel});

  final MethodChannel channel;

  @override
  Future<Uint8List> takePicture() async {
    final Uint8List? picture = await callNativeSide<Uint8List>(
      channel,
      'takePicture',
    );
    return picture!;
  }

  @override
  Future<ScreenElement?> readFocusedElement() async {
    return _readElement(
      await callNativeSide<Map<Object?, Object?>>(
        channel,
        'readFocusedElement',
      ),
    );
  }

  @override
  Future<ScreenElement?> findElementAt(ScreenPoint point) async {
    return _readElement(
      await callNativeSide<Map<Object?, Object?>>(
        channel,
        'findElementAt',
        _writePoint(point),
      ),
    );
  }

  @override
  Future<void> bringFormerApplicationToFront() {
    return callNativeSide<void>(channel, 'bringFormerApplicationToFront');
  }

  @override
  Future<void> openApplication(String name) {
    return _send('openApplication', <String, Object>{'name': name});
  }

  @override
  Future<void> movePointer(ScreenPoint point) {
    return _send('movePointer', _writePoint(point));
  }

  @override
  Future<void> click(ScreenPoint point) {
    return _send('click', _writePoint(point));
  }

  @override
  Future<void> typeText(String text) {
    return _send('typeText', <String, Object>{'text': text});
  }

  @override
  Future<void> pressKeys(List<String> keys) {
    return _send('pressKeys', <String, Object>{'keys': keys});
  }

  @override
  Future<void> scroll(ScreenPoint point, {required int lines}) {
    return _send('scroll', <String, Object>{
      ..._writePoint(point),
      'lines': lines,
    });
  }

  Future<void> _send(String method, Map<String, Object> arguments) {
    return callNativeSide<void>(channel, method, arguments);
  }

  Map<String, Object> _writePoint(ScreenPoint point) {
    return <String, Object>{'x': point.horizontal, 'y': point.vertical};
  }

  ScreenElement? _readElement(Map<Object?, Object?>? element) {
    if (element == null) {
      return null;
    }
    return ScreenElement(
      application: element['application']! as String,
      label: element['label']! as String,
      isPartOfThisApp: element['isPartOfThisApp']! as bool,
      holdsSecret: element['holdsSecret']! as bool,
    );
  }
}
