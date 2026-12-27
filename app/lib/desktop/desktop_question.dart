import 'package:flutter/foundation.dart';

@immutable
final class DesktopQuestion {
  const DesktopQuestion({
    required this.title,
    required this.detail,
    required this.place,
  });

  final String title;
  final String detail;
  final String place;

  @override
  bool operator ==(Object other) {
    return other is DesktopQuestion &&
        other.title == title &&
        other.detail == detail &&
        other.place == place;
  }

  @override
  int get hashCode => Object.hash(title, detail, place);
}
