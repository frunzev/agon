import 'dart:ui';

import 'package:flutter_test/flutter_test.dart';

final class RecordingCanvas extends Fake implements Canvas {
  final List<String> calls = <String>[];
  final List<Path> paths = <Path>[];
  final List<Paint> paints = <Paint>[];
  final List<double> scales = <double>[];

  @override
  void save() => calls.add('save');

  @override
  void restore() => calls.add('restore');

  @override
  void scale(double horizontal, [double? vertical]) {
    calls.add('scale');
    scales.add(horizontal);
    if (vertical != null && vertical != horizontal) {
      throw StateError('the icon must keep its proportions');
    }
  }

  @override
  void drawPath(Path path, Paint paint) {
    calls.add('drawPath');
    paths.add(path);
    paints.add(paint);
  }
}
