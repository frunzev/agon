import 'dart:async';

import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/screens/shared/deletion_prompts.dart';
import 'package:agent_orchestration/screens/shared/deletion_review.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/widgets/lists/item_action.dart';

const String openItemLabel = 'Open';
const String editItemLabel = 'Edit';
const String deleteItemLabel = 'Delete';

ItemAction buildRouteAction({
  required String label,
  required AppNavigation navigation,
  required AppRoute route,
}) {
  return ItemAction(
    label: label,
    onSelected: () => navigation.openRoute(route),
  );
}

ItemAction buildDeletionAction({
  required BuildContext context,
  required DeletionPrompt prompt,
  required RecordDeletion deleteRecord,
}) {
  return ItemAction(
    label: deleteItemLabel,
    onSelected: () => unawaited(
      reviewDeletionFromList(
        context: context,
        prompt: prompt,
        deleteRecord: deleteRecord,
      ),
    ),
  );
}
