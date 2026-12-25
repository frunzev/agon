import 'package:flutter/material.dart';

Typography buildUntrackedTypography({
  required TargetPlatform platform,
  required ColorScheme colorScheme,
}) {
  final Typography material = Typography.material2021(
    platform: platform,
    colorScheme: colorScheme,
  );
  return material.copyWith(
    englishLike: _removeTracking(material.englishLike),
    dense: _removeTracking(material.dense),
    tall: _removeTracking(material.tall),
  );
}

TextTheme _removeTracking(TextTheme styles) {
  return styles.apply(letterSpacingFactor: 0);
}
