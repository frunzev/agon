import 'package:flutter_test/flutter_test.dart';

import '../support/platform_icons.dart';

void main() {
  test('test_platform_icons_property_every_icon_shows_the_logo', () async {
    await expectLogo(<String, int>{
      for (final String folder in appleIconFolders)
        ...readAppleIconSides(folder),
      ...otherIconSides,
    });
  });
}
