import 'dart:ui' as ui;

import 'package:agent_orchestration/shared/desktop/agon_pictures.dart';
import 'package:agent_orchestration/shared/theme/app_colors.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/app_color_sets.dart';
import 'support/picture_colors.dart';

void main() {
  testWidgets(
    'test_draw_agon_pictures_property_the_look_colors_the_round_button',
    (WidgetTester tester) async {
      await tester.runAsync(() async {
        for (final Brightness brightness in Brightness.values) {
          final AppColors colors = appColorsFor(brightness);
          final Map<RoundButtonLook, Color> marks = <RoundButtonLook, Color>{
            RoundButtonLook.ready: colors.action,
            RoundButtonLook.private: colors.attention,
          };
          final Map<RoundButtonLook, Color> rings = <RoundButtonLook, Color>{
            RoundButtonLook.ready: colors.lineStrong,
            RoundButtonLook.private: colors.attention,
          };

          for (final RoundButtonLook look in RoundButtonLook.values) {
            final AgonPictures pictures = await drawAgonPictures(look, colors);
            final ui.Image button = await decodePicture(pictures.roundButton);
            final Set<Color> shownColors = await listSolidColors(button);

            expect(button.width, button.height);
            expect(shownColors, contains(colors.paper));
            expect(await readRingColor(button), rings[look]);
            for (final RoundButtonLook other in RoundButtonLook.values) {
              expect(shownColors.contains(marks[other]), other == look);
            }
          }
        }
      });
    },
  );

  testWidgets(
    'test_draw_agon_pictures_property_the_cursor_is_not_black_or_white',
    (WidgetTester tester) async {
      await tester.runAsync(() async {
        for (final Brightness brightness in Brightness.values) {
          final AppColors colors = appColorsFor(brightness);

          for (final RoundButtonLook look in RoundButtonLook.values) {
            final AgonPictures pictures = await drawAgonPictures(look, colors);
            final Set<Color> shownColors = await listSolidColors(
              await decodePicture(pictures.cursor),
            );

            expect(shownColors, contains(colors.action));
            expect(shownColors.intersection(userCursorColors), isEmpty);
          }
        }
      });
    },
  );
}
