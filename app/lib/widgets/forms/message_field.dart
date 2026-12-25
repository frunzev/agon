import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

import 'package:agent_orchestration/theme/input_text_style.dart';
import 'package:agent_orchestration/theme/layout_density.dart';

const int messageFieldMaximumLines = 8;

const List<LogicalKeyboardKey> _sendKeys = <LogicalKeyboardKey>[
  LogicalKeyboardKey.enter,
  LogicalKeyboardKey.numpadEnter,
];

const InputDecoration bareFieldDecoration = InputDecoration(
  isCollapsed: true,
  filled: false,
  contentPadding: EdgeInsets.zero,
  constraints: BoxConstraints(),
  border: InputBorder.none,
  enabledBorder: InputBorder.none,
  focusedBorder: InputBorder.none,
);

class MessageField extends StatelessWidget {
  const MessageField({
    required this.controller,
    required this.hintText,
    required this.fieldLabel,
    required this.onSend,
    this.border,
    super.key,
  }) : focusNode = null,
       _decoration = const InputDecoration();

  const MessageField.bare({
    required this.controller,
    required this.hintText,
    required this.fieldLabel,
    required this.onSend,
    required FocusNode this.focusNode,
    super.key,
  }) : border = null,
       _decoration = bareFieldDecoration;

  final TextEditingController controller;
  final String hintText;
  final String fieldLabel;
  final VoidCallback? onSend;
  final FocusNode? focusNode;
  final InputBorder? border;
  final InputDecoration _decoration;

  @override
  Widget build(BuildContext context) {
    final bool isBare = _decoration == bareFieldDecoration;
    final Widget field = Semantics(
      label: fieldLabel,
      child: TextField(
        controller: controller,
        focusNode: focusNode,
        minLines: 1,
        maxLines: messageFieldMaximumLines,
        style: isBare ? buildInputTextStyle(context) : null,
        decoration: _decoration.copyWith(
          hintText: hintText,
          hintMaxLines: 1,
          enabledBorder: border,
          focusedBorder: border,
        ),
      ),
    );

    if (LayoutDensity.of(context).isTouch) {
      return field;
    }

    return Focus(
      canRequestFocus: false,
      skipTraversal: true,
      onKeyEvent: _sendOnEnter,
      child: field,
    );
  }

  KeyEventResult _sendOnEnter(FocusNode node, KeyEvent event) {
    if (event is KeyUpEvent || !_sendKeys.contains(event.logicalKey)) {
      return KeyEventResult.ignored;
    }
    if (HardwareKeyboard.instance.isShiftPressed) {
      return KeyEventResult.ignored;
    }

    final bool isComposingText = !controller.value.composing.isCollapsed;
    if (isComposingText) {
      return KeyEventResult.ignored;
    }

    onSend?.call();
    return KeyEventResult.handled;
  }
}
