import 'dart:typed_data';
import 'dart:ui' as ui;

const int _bytesPerPixel = 4;
const int _solid = 255;
final Set<ui.Color> userCursorColors = <ui.Color>{
  const ui.Color(0xFF000000),
  const ui.Color(0xFFFFFFFF),
};

Future<ui.Image> decodePicture(Uint8List picture) async {
  final ui.Codec codec = await ui.instantiateImageCodec(picture);
  final ui.FrameInfo frame = await codec.getNextFrame();
  return frame.image;
}

Future<Set<ui.Color>> listSolidColors(ui.Image image) async {
  final ByteData pixels = (await image.toByteData())!;
  final Set<ui.Color> colors = <ui.Color>{};
  for (int i = 0; i < pixels.lengthInBytes; i += _bytesPerPixel) {
    if (pixels.getUint8(i + 3) == _solid) {
      colors.add(_readColor(pixels, i));
    }
  }
  return colors;
}

Future<ui.Color> readRingColor(ui.Image button) async {
  final ByteData pixels = (await button.toByteData())!;
  final int middleRow = button.height ~/ 2;
  final int ringPixel = middleRow * button.width + 1;
  return _readColor(pixels, ringPixel * _bytesPerPixel);
}

ui.Color _readColor(ByteData pixels, int start) {
  return ui.Color.fromARGB(
    pixels.getUint8(start + 3),
    pixels.getUint8(start),
    pixels.getUint8(start + 1),
    pixels.getUint8(start + 2),
  );
}
