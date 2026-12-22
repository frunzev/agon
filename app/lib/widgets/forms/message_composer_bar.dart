import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/theme/app_colors.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';

class MessageComposerBar extends StatelessWidget {
  const MessageComposerBar({
    required this.messageField,
    required this.sendButton,
    super.key,
  });

  final Widget messageField;
  final Widget sendButton;

  @override
  Widget build(BuildContext context) {
    return Container(
      padding: const EdgeInsets.only(top: AppSpacing.space3),
      decoration: const BoxDecoration(
        border: Border(top: BorderSide(color: AppColors.line)),
      ),
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.end,
        children: <Widget>[
          Expanded(child: messageField),
          const SizedBox(width: AppSpacing.space2),
          sendButton,
        ],
      ),
    );
  }
}
