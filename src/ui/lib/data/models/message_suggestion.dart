import 'package:flutter/foundation.dart';

@immutable
final class MessageSuggestion {
  const MessageSuggestion({required this.label, required this.detail});

  final String label;
  final String? detail;

  @override
  bool operator ==(Object other) {
    return other is MessageSuggestion &&
        other.label == label &&
        other.detail == detail;
  }

  @override
  int get hashCode => Object.hash(label, detail);
}
