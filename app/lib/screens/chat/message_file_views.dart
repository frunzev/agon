import 'dart:async';

import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/icons/app_icon_kind.dart';
import 'package:agent_orchestration/presentation/run_text.dart';
import 'package:agent_orchestration/screens/chat/file_chips.dart';
import 'package:agent_orchestration/screens/chat/message_box_note.dart';
import 'package:agent_orchestration/screens/chat/message_files.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/widgets/app_icon_button.dart';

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
          MessageBoxNote(
            icon: AppIconKind.alert,
            text: capitalizeFirstLetter(problem),
          ),
      ],
    );
  }
}
