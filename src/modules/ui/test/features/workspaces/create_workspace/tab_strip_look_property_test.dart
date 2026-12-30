import 'dart:math';
import 'dart:typed_data';
import 'dart:ui' as ui;

import 'package:agent_orchestration/features/workspaces/create_workspace/tab_strip.dart';
import 'package:agent_orchestration/shared/theme/app_colors.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:flutter/rendering.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/random_width_pages.dart';

const Key _strip = ValueKey<String>('strip');
const List<String> _labels = <String>['General', 'Agents', 'Rules'];
const int _bytesPerPixel = 4;

Future<ByteData> _readPixels(RenderRepaintBoundary strip) async {
  final ui.Image picture = await strip.toImage();
  final ByteData? pixels = await picture.toByteData();
  picture.dispose();
  return pixels!;
}

List<Color> _readColumn(
  ByteData pixels, {
  required Size size,
  required int column,
}) {
  final int rowLength = size.width.ceil() * _bytesPerPixel;
  final int first = column * _bytesPerPixel;
  return <Color>[
    for (int i = first; i < pixels.lengthInBytes; i += rowLength)
      Color.fromARGB(
        pixels.getUint8(i + 3),
        pixels.getUint8(i),
        pixels.getUint8(i + 1),
        pixels.getUint8(i + 2),
      ),
  ];
}

void main() {
  testWidgets('test_tab_strip_build_property_one_blue_line_above_the_grey', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(2407);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final int chosen = random.nextInt(_labels.length);
      final double width = await pumpAtRandomWidth(
        tester,
        random,
        child: RepaintBoundary(
          key: _strip,
          child: TabStrip(
            labels: _labels,
            selectedIndex: chosen,
            onSelected: (int _) {},
          ),
        ),
      );

      final RenderRepaintBoundary strip = tester.renderObject(
        find.byKey(_strip),
      );
      final ByteData? pixels = await tester.runAsync(() => _readPixels(strip));
      final Offset chosenTab = strip.globalToLocal(
        tester.getCenter(find.text(_labels[chosen])),
      );
      final List<Color> column = _readColumn(
        pixels!,
        size: strip.size,
        column: chosenTab.dx.floor(),
      );
      final AppColors colors = tester.element(find.byKey(_strip)).colors;
      final int blueLines = column
          .where((Color color) => color == colors.action)
          .length;

      expect(column.last, colors.line, reason: 'width $width');
      expect(column[column.length - 2], colors.action, reason: 'width $width');
      expect(blueLines, 1, reason: 'width $width');
    }
  });
}
