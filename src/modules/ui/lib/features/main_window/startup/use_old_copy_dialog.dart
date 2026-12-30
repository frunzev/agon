import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:agent_orchestration/shared/widgets/app_dialog.dart';
import 'package:flutter/material.dart';

const String useOldCopyLabel = 'Use this copy';
const String keepWaitingLabel = 'Keep waiting';
const String useOldCopyQuestion = 'Use this copy?';

enum OldCopyChoice { keepWaiting, useCopy }

class UseOldCopyDialog extends StatelessWidget {
  const UseOldCopyDialog({super.key});

  @override
  Widget build(BuildContext context) {
    final NavigatorState navigator = Navigator.of(context);

    return AppDialog(
      title: useOldCopyQuestion,
      content: const <Widget>[
        Text(
          'This computer becomes the app server. Work newer than the copy is '
          'lost, also when the other computer comes back.',
        ),
      ],
      actions: <Widget>[
        AppButton.secondary(
          label: keepWaitingLabel,
          onPressed: () => navigator.pop(OldCopyChoice.keepWaiting),
        ),
        AppButton.danger(
          label: useOldCopyLabel,
          onPressed: () => navigator.pop(OldCopyChoice.useCopy),
        ),
      ],
    );
  }
}
