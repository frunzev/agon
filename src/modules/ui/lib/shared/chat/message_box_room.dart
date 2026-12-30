import 'package:agent_orchestration/shared/widgets/forms/select_parts.dart';

enum MessageBoxRoom {
  wide(nameParts: SelectParts.whole, valueParts: SelectParts.whole),
  narrow(
    nameParts: SelectParts.leadingAndChevron,
    valueParts: SelectParts.whole,
  ),
  phone(
    nameParts: SelectParts.leadingOnly,
    valueParts: SelectParts.withoutChevron,
  );

  MessageBoxRoom({required this.nameParts, required this.valueParts});

  final SelectParts nameParts;
  final SelectParts valueParts;
}
