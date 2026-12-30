import 'dart:typed_data';

import 'package:agent_orchestration/shared/desktop/screen_element.dart';
import 'package:agent_orchestration/shared/desktop/screen_point.dart';

abstract interface class Computer {
  Future<Uint8List> takePicture();

  Future<ScreenElement?> readFocusedElement();

  Future<ScreenElement?> findElementAt(ScreenPoint point);

  Future<void> bringFormerApplicationToFront();

  Future<void> openApplication(String name);

  Future<void> movePointer(ScreenPoint point);

  Future<void> click(ScreenPoint point);

  Future<void> typeText(String text);

  Future<void> pressKeys(List<String> keys);

  Future<void> scroll(ScreenPoint point, {required int lines});
}
