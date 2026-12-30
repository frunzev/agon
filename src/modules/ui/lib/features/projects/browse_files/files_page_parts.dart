import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/widgets/mixed_text.dart';
import 'package:agent_orchestration/shared/widgets/page_header.dart';
import 'package:agent_orchestration/shared/widgets/status_label.dart';
import 'package:flutter/widgets.dart';

const String filesPageTitle = 'Files';
const String _filesPageSummary = 'Read only';

PageHeader buildFilesPageHeader({
  required String backLabel,
  required String? runnerName,
  required VoidCallback onBack,
}) {
  return PageHeader(
    title: filesPageTitle,
    summary: <TextSegment>[
      if (runnerName == null)
        const TextSegment(_filesPageSummary)
      else ...<TextSegment>[
        const TextSegment('$_filesPageSummary, from '),
        TextSegment.monospace(runnerName),
      ],
    ],
    backLink: BackLink(label: backLabel, onPressed: onBack),
  );
}

class FilesProblem extends StatelessWidget {
  const FilesProblem({required this.text, super.key});

  final String text;

  @override
  Widget build(BuildContext context) {
    return StatusLabel(
      text: text,
      tone: StatusTone.danger,
      icon: AppIconKind.alert,
    );
  }
}
