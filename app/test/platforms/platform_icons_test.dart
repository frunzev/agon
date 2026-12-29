import 'dart:convert';
import 'dart:io';
import 'dart:typed_data';
import 'dart:ui' as ui;

import 'package:flutter_test/flutter_test.dart';

const List<String> _appleIconFolders = <String>[
  'ios/Runner/Assets.xcassets/AppIcon.appiconset',
  'macos/Runner/Assets.xcassets/AppIcon.appiconset',
];
const Map<String, int> _otherIconSides = <String, int>{
  'android/app/src/main/res/mipmap-mdpi/ic_launcher.png': 48,
  'android/app/src/main/res/mipmap-hdpi/ic_launcher.png': 72,
  'android/app/src/main/res/mipmap-xhdpi/ic_launcher.png': 96,
  'android/app/src/main/res/mipmap-xxhdpi/ic_launcher.png': 144,
  'android/app/src/main/res/mipmap-xxxhdpi/ic_launcher.png': 192,
  'linux/runner/resources/app_icon.png': 256,
};
const List<int> _logoBlue = <int>[0x3b, 0x82, 0xf6, 0xff];
const int _smallestIconBlur = 12;

Map<String, int> _readAppleIconSides(String folder) {
  final Object? listing = jsonDecode(
    File('$folder/Contents.json').readAsStringSync(),
  );
  final List<Object?> entries =
      (listing! as Map<String, Object?>)['images']! as List<Object?>;
  return <String, int>{
    for (final Map<String, Object?> entry
        in entries.cast<Map<String, Object?>>())
      '$folder/${entry['filename']}':
          (double.parse((entry['size']! as String).split('x').first) *
                  int.parse((entry['scale']! as String).replaceAll('x', '')))
              .round(),
  };
}

Future<ui.Image> _readPicture(String path) async {
  final ui.Codec codec = await ui.instantiateImageCodec(
    File(path).readAsBytesSync(),
  );
  return (await codec.getNextFrame()).image;
}

void main() {
  test('test_platform_icons_property_every_icon_shows_the_logo', () async {
    final Map<String, int> iconSides = <String, int>{
      for (final String folder in _appleIconFolders)
        ..._readAppleIconSides(folder),
      ..._otherIconSides,
    };

    for (final MapEntry<String, int> icon in iconSides.entries) {
      final ui.Image picture = await _readPicture(icon.key);
      expect(picture.width, icon.value, reason: icon.key);
      expect(picture.height, icon.value, reason: icon.key);

      final ByteData pixels = (await picture.toByteData())!;
      final int middle = icon.value ~/ 2;
      final int offset = (middle * icon.value + middle) * 4;
      final List<int> middlePixel = pixels.buffer.asUint8List(offset, 4);
      for (final (int channel, int blue) in _logoBlue.indexed) {
        final Matcher isLogoBlue = closeTo(blue, _smallestIconBlur);
        expect(middlePixel[channel], isLogoBlue, reason: icon.key);
      }
    }
  });
}
