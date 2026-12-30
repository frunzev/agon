import 'dart:typed_data';
import 'dart:ui' as ui;

import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/icons/app_icon_painter.dart';
import 'package:agent_orchestration/shared/product_name.dart';
import 'package:agent_orchestration/shared/theme/app_colors.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:flutter/rendering.dart';

const double _pixelsPerPoint = 2;
const Size _buttonSize = Size.square(52);
const double _markSide = 26;
const double _arrowOutlineWidth = 1.5;
const Size _cursorSize = Size(72, 40);
const List<Offset> _arrowCorners = <Offset>[
  Offset(1, 1),
  Offset(1, 20),
  Offset(6, 15.5),
  Offset(9.5, 23),
  Offset(12.5, 21.5),
  Offset(9, 14.5),
  Offset(16, 14.5),
];
const Rect _nameTag = Rect.fromLTWH(16, 18, 50, 20);
const double _nameTextSize = 12;

enum RoundButtonLook { ready, private }

final class AgonPictures {
  const AgonPictures({required this.roundButton, required this.cursor});

  final Uint8List roundButton;
  final Uint8List cursor;
}

typedef _Drawing = void Function(Canvas canvas);

Future<AgonPictures> drawAgonPictures(
  RoundButtonLook look,
  AppColors colors,
) async {
  return AgonPictures(
    roundButton: await _drawPicture(
      _buttonSize,
      (Canvas canvas) => _drawRoundButton(canvas, look, colors),
    ),
    cursor: await _drawPicture(
      _cursorSize,
      (Canvas canvas) => _drawCursor(canvas, colors),
    ),
  );
}

Future<Uint8List> _drawPicture(Size size, _Drawing draw) async {
  final ui.PictureRecorder recorder = ui.PictureRecorder();
  final Canvas canvas = Canvas(recorder)..scale(_pixelsPerPoint);
  draw(canvas);

  final ui.Picture picture = recorder.endRecording();
  final Size pixels = size * _pixelsPerPoint;
  final ui.Image image = await picture.toImage(
    pixels.width.toInt(),
    pixels.height.toInt(),
  );
  final ByteData? encoded = await image.toByteData(
    format: ui.ImageByteFormat.png,
  );
  picture.dispose();
  image.dispose();
  return encoded!.buffer.asUint8List();
}

void _drawRoundButton(Canvas canvas, RoundButtonLook look, AppColors colors) {
  final ({Color mark, Color ring}) shades = switch (look) {
    RoundButtonLook.ready => (mark: colors.action, ring: colors.lineStrong),
    RoundButtonLook.private => (
      mark: colors.attention,
      ring: colors.attention,
    ),
  };
  final Offset center = _buttonSize.center(Offset.zero);
  final double radius = (_buttonSize.width - AppBorders.thin) / 2;
  final Paint ring = Paint()
    ..color = shades.ring
    ..style = PaintingStyle.stroke
    ..strokeWidth = AppBorders.thin;
  canvas
    ..drawCircle(center, radius, Paint()..color = colors.paper)
    ..drawCircle(center, radius, ring)
    ..translate(center.dx - _markSide / 2, center.dy - _markSide / 2);

  AppIconPainter(
    kind: AppIconKind.agon,
    color: shades.mark,
  ).paint(canvas, const Size.square(_markSide));
}

void _drawCursor(Canvas canvas, AppColors colors) {
  final Path arrow = Path()..addPolygon(_arrowCorners, true);
  final Paint outline = Paint()
    ..color = colors.paper
    ..style = PaintingStyle.stroke
    ..strokeJoin = StrokeJoin.round
    ..strokeWidth = _arrowOutlineWidth;
  final Paint fill = Paint()..color = colors.action;
  final RRect tag = RRect.fromRectAndRadius(
    _nameTag,
    Radius.circular(_nameTag.height / 2),
  );
  canvas
    ..drawPath(arrow, fill)
    ..drawPath(arrow, outline)
    ..drawRRect(tag, fill);

  final TextPainter name = TextPainter(
    text: TextSpan(
      text: productName,
      style: TextStyle(
        color: colors.onFill,
        fontSize: _nameTextSize,
        fontWeight: FontWeight.w600,
      ),
    ),
    textDirection: TextDirection.ltr,
  )..layout();
  final Offset nameCorner = _nameTag.center - name.size.center(Offset.zero);
  name
    ..paint(canvas, nameCorner)
    ..dispose();
}
