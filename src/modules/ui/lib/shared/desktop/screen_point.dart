import 'package:flutter/foundation.dart';

@immutable
final class ScreenPoint {
  const ScreenPoint({required this.horizontal, required this.vertical});

  final int horizontal;
  final int vertical;

  @override
  bool operator ==(Object other) =>
      other is ScreenPoint &&
      other.horizontal == horizontal &&
      other.vertical == vertical;

  @override
  int get hashCode => Object.hash(horizontal, vertical);
}
