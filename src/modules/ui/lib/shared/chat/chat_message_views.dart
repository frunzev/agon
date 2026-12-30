import 'dart:math';

import 'package:agent_orchestration/shared/chat/attached_files_view.dart';
import 'package:agent_orchestration/shared/chat/attached_picture.dart';
import 'package:agent_orchestration/shared/content/markdown_view.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/rules/agon_messages.dart';
import 'package:agent_orchestration/shared/data/rules/attached_files.dart';
import 'package:agent_orchestration/shared/icons/app_icon.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/product_name.dart';
import 'package:agent_orchestration/shared/theme/app_colors.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/app_typography.dart';
import 'package:agent_orchestration/shared/theme/input_text_style.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/blinking_cursor.dart';
import 'package:agent_orchestration/shared/widgets/log_block.dart';
import 'package:agent_orchestration/shared/widgets/status_label.dart';
import 'package:flutter/widgets.dart';

const double _userMessageWidthShare = 0.85;
const String readMessageText = 'Read';
const String agonAuthorText = '$productName wrote';
const BorderRadius _userMessageCorners = BorderRadius.only(
  topLeft: Radius.circular(AppRadii.composer),
  topRight: Radius.circular(AppRadii.composer),
  bottomLeft: Radius.circular(AppRadii.composer),
  bottomRight: Radius.circular(AppSpacing.space1),
);

TextStyle buildRunMessageStyle(BuildContext context) {
  return buildInputTextStyle(context).copyWith(height: AppLineHeights.message);
}

TextStyle _buildMessageStyle(BuildContext context) {
  return context.textStyles.body.copyWith(height: AppLineHeights.message);
}

class AgentMessageView extends StatelessWidget {
  const AgentMessageView({
    required this.speaker,
    required this.text,
    required this.cursor,
    required this.readPicture,
    this.textStyle,
    super.key,
  });

  final String speaker;
  final String text;
  final CursorVisibility cursor;
  final PictureReading readPicture;
  final TextStyle? textStyle;

  @override
  Widget build(BuildContext context) {
    final MessageContent content = readAttachedFiles(text);
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      spacing: AppSpacing.space1,
      children: <Widget>[
        Text(speaker, style: context.textStyles.smallMuted),
        if (content.text.isNotEmpty)
          DefaultTextStyle.merge(
            style: textStyle ?? _buildMessageStyle(context),
            child: MarkdownView(
              text: content.text,
              maximumWidth: AppSizes.chatWidth,
            ),
          ),
        if (content.files.isNotEmpty)
          AttachedFilesView(files: content.files, readPicture: readPicture),
        if (cursor == CursorVisibility.shown) const BlinkingCursor(),
      ],
    );
  }
}

class WorkingAgentView extends StatelessWidget {
  const WorkingAgentView({
    required this.speaker,
    required this.action,
    super.key,
  });

  final String speaker;
  final String action;

  @override
  Widget build(BuildContext context) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      spacing: AppSpacing.space1,
      children: <Widget>[
        Text(speaker, style: context.textStyles.smallMuted),
        Text.rich(
          TextSpan(
            text: action,
            children: const <InlineSpan>[WidgetSpan(child: BlinkingCursor())],
          ),
          style: buildRunMessageStyle(context),
        ),
      ],
    );
  }
}

class UserMessageView extends StatelessWidget {
  const UserMessageView({
    required this.message,
    required this.runnerName,
    required this.availableWidth,
    required this.readPicture,
    this.textStyle,
    super.key,
  });

  final ChatMessage message;
  final String runnerName;
  final double availableWidth;
  final PictureReading readPicture;
  final TextStyle? textStyle;

  @override
  Widget build(BuildContext context) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.end,
      spacing: AppSpacing.space5,
      children: <Widget>[
        _buildBubble(context),
        if (message.waitingToSend)
          StatusLabel(
            text: 'Sends when $runnerName is back',
            tone: StatusTone.muted,
            icon: AppIconKind.clock,
          ),
        if (message.readAt != null)
          const StatusLabel(
            text: readMessageText,
            tone: StatusTone.muted,
            icon: AppIconKind.check,
          ),
      ],
    );
  }

  Widget _buildBubble(BuildContext context) {
    final AppColors colors = context.colors;
    final String? agonMessage = readAgonMessage(message.text);
    final bool isFromAgon = agonMessage != null;
    final MessageContent content = readAttachedFiles(
      agonMessage ?? message.text,
    );
    final double maximumWidth = min(
      AppSizes.measure,
      availableWidth * _userMessageWidthShare,
    );
    return Container(
      constraints: BoxConstraints(maxWidth: maximumWidth),
      padding: const EdgeInsets.symmetric(
        horizontal: AppSpacing.space4,
        vertical: AppSpacing.space2,
      ),
      decoration: BoxDecoration(
        color: isFromAgon ? null : colors.actionTint,
        border: isFromAgon ? Border.all(color: colors.line) : null,
        borderRadius: _userMessageCorners,
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        spacing: AppSpacing.space1,
        children: <Widget>[
          if (isFromAgon) const _AgonAuthor(),
          if (content.text.isNotEmpty)
            Text(
              content.text,
              style: textStyle ?? _buildMessageStyle(context),
            ),
          if (content.files.isNotEmpty)
            AttachedFilesView(files: content.files, readPicture: readPicture),
        ],
      ),
    );
  }
}

class _AgonAuthor extends StatelessWidget {
  const _AgonAuthor();

  @override
  Widget build(BuildContext context) {
    return Row(
      mainAxisSize: MainAxisSize.min,
      spacing: AppSpacing.space2,
      children: <Widget>[
        AppIcon(
          AppIconKind.agon,
          size: AppIconSize.small,
          color: context.colors.action,
        ),
        Flexible(
          child: Text(agonAuthorText, style: context.textStyles.smallMuted),
        ),
      ],
    );
  }
}
