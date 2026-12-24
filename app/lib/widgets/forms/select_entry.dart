import 'package:flutter/widgets.dart';

sealed class SelectEntry<T> {
  const SelectEntry();
}

final class SelectOption<T> extends SelectEntry<T> {
  const SelectOption({
    required this.value,
    required this.label,
    this.detail,
    this.leading,
    this.isEnabled = true,
  });

  final T value;
  final String label;
  final String? detail;
  final Widget? leading;
  final bool isEnabled;
}

final class SelectGroupHeading<T> extends SelectEntry<T> {
  const SelectGroupHeading(this.label);

  final String label;
}
