import 'package:flutter/foundation.dart';

@immutable
final class StepLimits {
  StepLimits({
    required this.timeLimitSeconds,
    required List<String> allowedHosts,
  }) : allowedHosts = List<String>.unmodifiable(allowedHosts);

  const StepLimits.none()
    : timeLimitSeconds = null,
      allowedHosts = const <String>[];

  final int? timeLimitSeconds;
  final List<String> allowedHosts;

  @override
  bool operator ==(Object other) {
    return other is StepLimits &&
        other.timeLimitSeconds == timeLimitSeconds &&
        listEquals(other.allowedHosts, allowedHosts);
  }

  @override
  int get hashCode {
    return Object.hash(timeLimitSeconds, Object.hashAll(allowedHosts));
  }
}
