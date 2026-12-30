import 'dart:math';

import 'package:flutter/services.dart';
import 'package:flutter/widgets.dart';

const String erasableMark = '\u{200b}';

final class TerminalField extends EditableText {
  TerminalField({
    required super.controller,
    required super.focusNode,
    required super.style,
    required super.cursorColor,
    required super.backgroundCursorColor,
    super.key,
  }) : super(
         maxLines: null,
         autocorrect: false,
         enableSuggestions: false,
         smartDashesType: SmartDashesType.disabled,
         smartQuotesType: SmartQuotesType.disabled,
       );

  @override
  EditableTextState createState() => _TerminalFieldState();
}

final class _TerminalFieldState extends EditableTextState
    with DeltaTextInputClient {
  String _systemText = erasableMark;
  String _sentText = erasableMark;

  @override
  TextInputConfiguration get textInputConfiguration =>
      super.textInputConfiguration.copyWith(enableDeltaModel: true);

  @override
  void updateEditingValueWithDeltas(List<TextEditingDelta> deltas) {
    for (final TextEditingDelta delta in deltas) {
      if (delta.oldText != _systemText) {
        _sentText = erasableMark;
      }
      final TextEditingValue changed = delta.apply(TextEditingValue.empty);
      _systemText = changed.text;
      updateEditingValue(_leaveOutSentText(changed));
      if (!changed.isComposingRangeValid) {
        _sentText = changed.text;
      }
    }
  }

  TextEditingValue _leaveOutSentText(TextEditingValue changed) {
    if (!changed.text.startsWith(_sentText)) {
      return TextEditingValue.empty;
    }
    final String text =
        '$erasableMark${changed.text.substring(_sentText.length)}';
    final int shift = text.length - changed.text.length;
    return TextEditingValue(
      text: text,
      selection: TextSelection.collapsed(offset: text.length),
      composing: changed.isComposingRangeValid
          ? TextRange(
              start: max(changed.composing.start + shift, erasableMark.length),
              end: max(changed.composing.end + shift, erasableMark.length),
            )
          : TextRange.empty,
    );
  }
}
