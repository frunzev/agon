import 'dart:async';

import 'package:agent_orchestration/shared/chat/file_chips.dart';
import 'package:agent_orchestration/shared/chat/message_box_note.dart';
import 'package:agent_orchestration/shared/chat/message_files.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/widgets/app_icon_button.dart';
import 'package:flutter/widgets.dart';

class AddFileButton extends StatelessWidget {
  const AddFileButton({required this.files, super.key});

  final MessageFiles files;

  @override
  Widget build(BuildContext context) {
    return AppIconButton.roundQuiet(
      label: addFileLabel,
      icon: AppIconKind.plus,
      onPressed: files.isAdding ? null : () => unawaited(files.chooseFiles()),
    );
  }
}

Widget? buildMessageContext({
  required Widget? contextRow,
  required MessageFiles? files,
}) {
  if (files == null || files.hasNothingToShow) {
    return contextRow;
  }
  return MessageContext(contextRow: contextRow, files: files);
}

class MessageContext extends StatelessWidget {
  const MessageContext({
    required this.contextRow,
    required this.files,
    super.key,
  });

  final Widget? contextRow;
  final MessageFiles files;

  @override
  Widget build(BuildContext context) {
    final String? problem = files.problem;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      spacing: AppSpacing.space1,
      children: <Widget>[
        ?contextRow,
        if (files.files.isNotEmpty)
          FileChips(files: files.files, onRemoved: files.remove),
        if (problem != null)
          MessageBoxNote(icon: AppIconKind.alert, text: problem),
      ],
    );
  }
}
