import 'dart:math';

import 'package:agent_orchestration/shared/chat/picture_window.dart';
import 'package:agent_orchestration/shared/widgets/app_icon_button.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/fresh_app_pumps.dart';
import '../../support/gallery/gallery_file_texts.dart';
import '../../support/random_inputs.dart';

const double _windowMargin = 16;
const double _roomAroundClose = 8;
const double _pictureGap = 12;
const double _tolerance = 0.5;

void main() {
  testWidgets('test_build_bar_property_stands_as_on_the_page', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(91107);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final String name = '${randomWordPhrase(random).trim()}.png';
      await pumpInFreshAppAtRandomWidth(
        tester,
        random: random,
        child: PictureWindow(
          name: name,
          picture: MemoryImage(galleryIconBytes),
        ),
      );

      final Finder barOfName = find.ancestor(
        of: find.text(name),
        matching: find.byType(Material),
      );
      final Rect bar = tester.getRect(barOfName.first);
      final Rect close = tester.getRect(find.byType(AppIconButton));
      final Rect picture = tester.getRect(find.byType(InteractiveViewer));
      final double windowWidth = tester.view.physicalSize.width;

      expect(bar.topLeft, const Offset(_windowMargin, _windowMargin));
      expect(bar.right, closeTo(windowWidth - _windowMargin, _tolerance));
      expect(bar.height, closeTo(close.height + _roomAroundClose, _tolerance));
      expect(picture.top - bar.bottom, closeTo(_pictureGap, _tolerance));
    }
  });
}
