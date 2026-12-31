import 'package:agent_orchestration/shared/data/models/unconfirmed_item.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';

const String unconfirmedSectionTitle = 'Confirm before agents use it';
const String finishedSectionTitle = 'Finished tasks';
const String unconfirmedExplanation =
    'None of your devices vouched for these yet. Agents only work with what '
    'you confirmed.';
const String finishedExplanation =
    'Confirm one only if an agent should work on it again.';

const String _laterLineIndent = '    ';

String indentLaterLines(String text) {
  return text.split('\n').join('\n$_laterLineIndent');
}

String labelUnconfirmedKind(UnconfirmedKind kind) {
  return switch (kind) {
    UnconfirmedKind.workspaceApprovals ||
    UnconfirmedKind.workspaceProtection => 'Workspace setting',
    UnconfirmedKind.project => 'Project',
    UnconfirmedKind.rule => 'Rule',
    UnconfirmedKind.skill => 'Skill',
    UnconfirmedKind.task => 'Task',
  };
}

String labelUnconfirmedState(UnconfirmedItem item) {
  return item.isFinished ? 'Finished' : 'Not confirmed';
}

AppIconKind chooseUnconfirmedIcon(UnconfirmedKind kind) {
  return switch (kind) {
    UnconfirmedKind.workspaceApprovals ||
    UnconfirmedKind.workspaceProtection => AppIconKind.settings,
    UnconfirmedKind.project => AppIconKind.project,
    UnconfirmedKind.rule => AppIconKind.rules,
    UnconfirmedKind.skill => AppIconKind.skills,
    UnconfirmedKind.task => AppIconKind.tasks,
  };
}
