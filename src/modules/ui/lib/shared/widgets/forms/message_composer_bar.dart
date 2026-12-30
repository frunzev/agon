import 'package:agent_orchestration/shared/theme/app_colors.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:flutter/material.dart';

class MessageComposerBar extends StatefulWidget {
  const MessageComposerBar({
    required this.messageField,
    required this.sendButton,
    this.contextRow,
    this.addButton,
    this.microphoneButton,
    this.notes = const <Widget>[],
    this.problemNote,
    this.settings = const <Widget>[],
    super.key,
  });

  final Widget messageField;
  final Widget sendButton;
  final Widget? contextRow;
  final Widget? addButton;
  final Widget? microphoneButton;
  final List<Widget> notes;
  final Widget? problemNote;
  final List<Widget> settings;

  @override
  State<MessageComposerBar> createState() => _MessageComposerBarState();
}

class _MessageComposerBarState extends State<MessageComposerBar> {
  bool _isWriting = false;
  bool _isHovered = false;

  @override
  Widget build(BuildContext context) {
    final AppColors colors = context.colors;
    final Widget? contextRow = widget.contextRow;

    return MouseRegion(
      onEnter: (_) => setState(() => _isHovered = true),
      onExit: (_) => setState(() => _isHovered = false),
      child: Container(
        padding: const EdgeInsets.all(AppSpacing.space2),
        decoration: BoxDecoration(
          color: colors.raised,
          border: Border.all(color: _chooseBorderColor(colors)),
          borderRadius: BorderRadius.circular(AppRadii.composer),
          boxShadow: <BoxShadow>[
            if (_isWriting)
              BoxShadow(
                color: colors.actionTint,
                spreadRadius: AppBorders.fieldRing,
              ),
          ],
        ),
        child: Material(
          type: MaterialType.transparency,
          child: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.stretch,
            spacing: AppSpacing.space1,
            children: <Widget>[
              if (contextRow != null)
                Padding(
                  padding: const EdgeInsets.fromLTRB(
                    AppSpacing.space1,
                    AppSpacing.space1,
                    AppSpacing.space1,
                    0,
                  ),
                  child: contextRow,
                ),
              Focus(
                canRequestFocus: false,
                skipTraversal: true,
                onFocusChange: _showWriting,
                child: Padding(
                  padding: const EdgeInsets.all(AppSpacing.space2),
                  child: widget.messageField,
                ),
              ),
              ...widget.notes,
              ?widget.problemNote,
              Row(
                crossAxisAlignment: CrossAxisAlignment.end,
                spacing: AppSpacing.space1,
                children: <Widget>[
                  ?widget.addButton,
                  Expanded(
                    child: SingleChildScrollView(
                      scrollDirection: Axis.horizontal,
                      child: Row(children: widget.settings),
                    ),
                  ),
                  ?widget.microphoneButton,
                  widget.sendButton,
                ],
              ),
            ],
          ),
        ),
      ),
    );
  }

  Color _chooseBorderColor(AppColors colors) {
    if (widget.problemNote != null) {
      return colors.danger;
    }
    if (_isWriting) {
      return colors.action;
    }
    if (_isHovered) {
      return colors.inkMuted;
    }
    return colors.lineStrong;
  }

  void _showWriting(bool isWriting) {
    setState(() => _isWriting = isWriting);
  }
}
