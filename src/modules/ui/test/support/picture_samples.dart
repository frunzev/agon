import 'dart:typed_data';
import 'dart:ui' as ui;

import 'package:agent_orchestration/shared/chat/chat_picture.dart';
import 'package:agent_orchestration/shared/chat/picture_window.dart';
import 'package:agent_orchestration/shared/data/models/attached_file.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import 'gallery/gallery_file_texts.dart';

const Duration _decodingTime = Duration(milliseconds: 40);
const int _decodingRounds = 5;

Future<Uint8List> readSamplePicture(AttachedFile _) async => galleryIconBytes;

Future<Uint8List> encodeSamplePicture({
  required int width,
  required int height,
}) async {
  final ui.PictureRecorder recorder = ui.PictureRecorder();
  final Rect area = Offset.zero & Size(width.toDouble(), height.toDouble());
  final Paint paint = Paint()..color = const Color(0xFF14B8A6);
  Canvas(recorder).drawRect(area, paint);
  final ui.Picture picture = recorder.endRecording();
  final ui.Image image = await picture.toImage(width, height);
  final ByteData? encoded = await image.toByteData(
    format: ui.ImageByteFormat.png,
  );
  image.dispose();
  picture.dispose();
  return encoded!.buffer.asUint8List();
}

Future<void> decodePictures(WidgetTester tester) async {
  for (int round = 0; round < _decodingRounds; round += 1) {
    await tester.runAsync(() => Future<void>.delayed(_decodingTime));
    await tester.pump();
  }
}

Finder _findDrawnPicture() {
  return find.byWidgetPredicate(
    (Widget widget) => widget is RawImage && widget.image != null,
  );
}

Finder findPictureInChat(String fileName) {
  return find.descendant(
    of: find.widgetWithText(ChatPicture, fileName),
    matching: _findDrawnPicture(),
  );
}

Finder findPictureInFullSize(String fileName) {
  return find.descendant(
    of: find.widgetWithText(PictureWindow, fileName),
    matching: _findDrawnPicture(),
  );
}
