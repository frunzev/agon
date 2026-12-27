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
    final int alpha = pixels.getUint8(i + 3);
    if (alpha == _solid) {
      colors.add(
        ui.Color.fromARGB(
          alpha,
          pixels.getUint8(i),
          pixels.getUint8(i + 1),
          pixels.getUint8(i + 2),
        ),
      );
    }
  }
  return colors;
}
