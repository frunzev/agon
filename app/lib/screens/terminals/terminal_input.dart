import 'package:flutter/foundation.dart';
import 'package:flutter/services.dart';
import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/screens/terminals/terminal_keys.dart';
import 'package:agent_orchestration/theme/app_colors.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/theme/theme_context.dart';

const String terminalInputLabel = 'Terminal input';
const String _erasableMark = '\u{200b}';
const TextEditingValue _emptyInput = TextEditingValue(
  text: _erasableMark,
  selection: TextSelection.collapsed(offset: _erasableMark.length),
);
final RegExp _lineBreak = RegExp(r'\r\n|\n');

String encodeTypedText(String fieldText) {
  if (fieldText.isEmpty) {
    return backspaceSequence;
  }
  return fieldText
      .replaceFirst(_erasableMark, '')
      .replaceAll(_lineBreak, enterSequence);
}

class TerminalInput extends StatefulWidget {
  const TerminalInput({required this.onTyped, super.key});

  final ValueChanged<String> onTyped;

  @override
  State<TerminalInput> createState() => TerminalInputState();
}

class TerminalInputState extends State<TerminalInput> {
  final GlobalKey<EditableTextState> _editable =
      GlobalKey<EditableTextState>();
  final TextEditingController _typed = TextEditingController.fromValue(
    _emptyInput,
  );
  late final FocusNode _focus = FocusNode(onKeyEvent: _sendKey);

  @override
  void initState() {
    super.initState();
    _typed.addListener(_sendTypedText);
    _focus.requestFocus();
  }

  @override
  void dispose() {
    _focus.dispose();
    _typed.dispose();
    super.dispose();
  }

  void startTyping() {
    _editable.currentState!.requestKeyboard();
  }

  @override
  Widget build(BuildContext context) {
    return Semantics(
      label: terminalInputLabel,
      child: SizedBox.square(
        dimension: AppBorders.thin,
        child: Opacity(
          opacity: 0,
          child: EditableText(
            key: _editable,
            controller: _typed,
            focusNode: _focus,
            style: context.textStyles.code,
            cursorColor: AppColors.transparent,
            backgroundCursorColor: AppColors.transparent,
            maxLines: null,
            autocorrect: false,
            enableSuggestions: false,
            smartDashesType: SmartDashesType.disabled,
            smartQuotesType: SmartQuotesType.disabled,
          ),
        ),
      ),
    );
  }

  KeyEventResult _sendKey(FocusNode node, KeyEvent event) {
    if (event is KeyUpEvent || _typed.value.isComposingRangeValid) {
      return KeyEventResult.ignored;
    }
    final String? keys = encodeTerminalKey(
      key: event.logicalKey,
      modifiers: readPressedModifiers(HardwareKeyboard.instance),
      platform: defaultTargetPlatform,
    );
    if (keys == null) {
      return KeyEventResult.ignored;
    }
    widget.onTyped(keys);
    return KeyEventResult.handled;
  }

  void _sendTypedText() {
    final TextEditingValue typed = _typed.value;
    if (typed.isComposingRangeValid || typed.text == _erasableMark) {
      return;
    }
    _typed.value = _emptyInput;
    widget.onTyped(encodeTypedText(typed.text));
  }
}
