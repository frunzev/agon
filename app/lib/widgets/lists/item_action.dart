import 'package:flutter/foundation.dart';

final class ItemAction {
  const ItemAction({required this.label, required this.onSelected});

  final String label;
  final VoidCallback onSelected;
}
