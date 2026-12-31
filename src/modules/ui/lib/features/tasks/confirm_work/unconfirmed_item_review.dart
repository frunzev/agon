import 'package:agent_orchestration/features/tasks/confirm_work/confirm_item_dialog.dart';
import 'package:agent_orchestration/shared/data/models/unconfirmed_item.dart';
import 'package:agent_orchestration/shared/data/repository/unconfirmed_work_repository.dart';
import 'package:agent_orchestration/shared/parts/action_refusal.dart';
import 'package:agent_orchestration/shared/widgets/app_dialog.dart';
import 'package:flutter/widgets.dart';

Future<void> reviewUnconfirmedItem({
  required BuildContext context,
  required UnconfirmedItem item,
  required UnconfirmedWorkRepository repository,
}) async {
  final BuildContext rootContext = Navigator.of(
    context,
    rootNavigator: true,
  ).context;
  final bool? isConfirmed = await showAppDialog<bool>(
    context: context,
    builder: (BuildContext _) => ConfirmItemDialog(item: item),
  );
  if (isConfirmed != true || !rootContext.mounted) {
    return;
  }

  await runShowingRefusal(
    context: rootContext,
    title: item.name,
    actionLabel: confirmItemLabel,
    action: () => repository.confirmItem(item),
  );
}
