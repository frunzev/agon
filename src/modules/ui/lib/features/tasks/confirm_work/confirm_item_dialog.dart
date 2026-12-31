import 'package:agent_orchestration/features/tasks/confirm_work/unconfirmed_text.dart';
import 'package:agent_orchestration/shared/data/models/unconfirmed_item.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:agent_orchestration/shared/widgets/app_dialog.dart';
import 'package:agent_orchestration/shared/widgets/code_block.dart';
import 'package:flutter/material.dart';

const String confirmItemLabel = 'Confirm';
const String cancelConfirmLabel = 'Cancel';

class ConfirmItemDialog extends StatelessWidget {
  const ConfirmItemDialog({required this.item, super.key});

  final UnconfirmedItem item;

  @override
  Widget build(BuildContext context) {
    final NavigatorState navigator = Navigator.of(context);

    return AppDialog(
      title: '${labelUnconfirmedKind(item.kind)}: ${item.name}',
      content: <Widget>[
        const Text('Is this what you want agents to work with?'),
        WrappedCodeBlock(
          text: <String>[
            for (final UnconfirmedFact fact in item.facts)
              '${fact.label}: ${indentLaterLines(fact.text)}',
          ].join('\n'),
        ),
        const DialogNote('If you did not write this, do not confirm it.'),
      ],
      actions: <Widget>[
        AppButton.secondary(
          label: cancelConfirmLabel,
          onPressed: () => navigator.pop(false),
        ),
        AppButton.primary(
          label: confirmItemLabel,
          onPressed: () => navigator.pop(true),
        ),
      ],
    );
  }
}
