import 'dart:ui' as ui;

import 'package:agent_orchestration/desktop/agon_pictures.dart';
import 'package:agent_orchestration/theme/app_palettes.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import 'support/picture_colors.dart';

void main() {
  testWidgets(
    'test_draw_agon_pictures_property_the_look_colors_the_round_button',
    (WidgetTester tester) async {
      await tester.runAsync(() async {
        final Map<RoundButtonLook, Color> marks = <RoundButtonLook, Color>{
          RoundButtonLook.ready: darkAppColors.action,
          RoundButtonLook.private: darkAppColors.attention,
        };

        for (final RoundButtonLook look in RoundButtonLook.values) {
          final AgonPictures pictures = await drawAgonPictures(look);
          final ui.Image button = await decodePicture(pictures.roundButton);
          final Set<Color> colors = await listSolidColors(button);

          expect(button.width, button.height);
          for (final RoundButtonLook other in RoundButtonLook.values) {
            expect(colors.contains(marks[other]), other == look);
          }
        }
      });
    },
  );

  testWidgets(
    'test_draw_agon_pictures_property_the_cursor_is_not_black_or_white',
    (WidgetTester tester) async {
      await tester.runAsync(() async {
        for (final RoundButtonLook look in RoundButtonLook.values) {
          final AgonPictures pictures = await drawAgonPictures(look);
          final Set<Color> colors = await listSolidColors(
            await decodePicture(pictures.cursor),
          );

          expect(colors, contains(darkAppColors.action));
          expect(colors.intersection(userCursorColors), isEmpty);
        }
      });
    },
  );
}
