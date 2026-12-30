import 'package:agent_orchestration/features/tasks/use_terminal/terminal_offer.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:agent_orchestration/shared/widgets/app_dialog.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_row_data.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_row_main.dart';
import 'package:agent_orchestration/shared/widgets/lists/responsive_list.dart';
import 'package:flutter/widgets.dart';

const String chooseRunnerQuestion = 'Which runner should it open on?';
const String _cancelLabel = 'Cancel';

class ChooseTerminalRunnerDialog extends StatelessWidget {
  const ChooseTerminalRunnerDialog({required this.runners, super.key});

  final List<Device> runners;

  @override
  Widget build(BuildContext context) {
    final NavigatorState navigator = Navigator.of(context);
    final List<ListRowData> rows = <ListRowData>[
      for (final Device runner in runners)
        ListRowData(
          key: ValueKey<DeviceId>(runner.id),
          main: ListRowMain.monospace(title: runner.name),
          onTap: () => navigator.pop(runner.id),
        ),
    ];
    return AppDialog(
      title: newTerminalLabel,
      content: <Widget>[
        const Text(chooseRunnerQuestion),
        ResponsiveList.plain(rows: rows),
      ],
      actions: <Widget>[
        AppButton.secondary(label: _cancelLabel, onPressed: navigator.pop),
      ],
    );
  }
}
