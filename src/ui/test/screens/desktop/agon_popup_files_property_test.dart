import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import '../../desktop/support/desktop_windows.dart';
import '../../support/random_inputs.dart';

const int _mostFiles = 3;

List<String> _randomFileNames(Random random) {
  final int count = 1 + random.nextInt(_mostFiles);
  return <String>[
    for (int number = 0; number < count; number += 1)
      'picture ${randomWordPhrase(random)} $number.png',
  ];
}

void main() {
  testWidgets('test_agon_popup_property_files_stay_until_they_are_sent', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(210061);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final DesktopWindows windows = await openWindowsWithPopup(tester);
      final List<String> names = _randomFileNames(random);

      await windows.addPopupFiles(names);
      await windows.closePopup();
      await windows.openPopup();
      expect(windows.listPopupFiles(), names);

      await windows.writeIn(windows.popup, 'Look at these');
      await windows.closePopup();
      await windows.openPopup();
      expect(windows.listPopupFiles(), isEmpty);
      for (final String name in names) {
        expect(windows.agon.receivedMessages.single, contains(name));
      }
    }
  });
}
