import 'package:agent_orchestration/data/gallery/gallery_identifiers.dart';
import 'package:agent_orchestration/data/gallery/gallery_moments.dart';
import 'package:agent_orchestration/data/models/approval.dart';
import 'package:agent_orchestration/data/models/diff_line.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';

const ApprovalId _runReleaseTestsApprovalId = ApprovalId(
  'approval-run-release-tests',
);
const ApprovalId _improveChangelogEntriesApprovalId = ApprovalId(
  'approval-improve-changelog-entries',
);

final ApprovalRequest galleryRunCommandApproval = ApprovalRequest(
  id: _runReleaseTestsApprovalId,
  runId: GalleryRunIds.release42,
  action: const RunCommandAction(
    tool: 'Bash',
    summary: 'Run the tests',
    command: 'xcodebuild test -scheme App',
  ),
  requestedBy: GalleryDeviceIds.macStudio,
  requestedAt: galleryToday(14, 9, 20),
  decision: null,
);

final ApprovalRequest galleryImproveSkillApproval = ApprovalRequest(
  id: _improveChangelogEntriesApprovalId,
  runId: GalleryRunIds.release41,
  action: ImproveSkillAction(
    summary: '2 lines added, 1 line removed',
    preview: SkillChangePreview(
      skillName: 'changelog-entries',
      lines: const <DiffLine>[
        DiffLine(
          change: DiffLineChange.unchanged,
          text: 'Add one entry per merged pull request.',
        ),
        DiffLine(
          change: DiffLineChange.removed,
          text: 'Write each entry in the past tense.',
        ),
        DiffLine(
          change: DiffLineChange.added,
          text: 'Write each entry in the present tense.',
        ),
        DiffLine(
          change: DiffLineChange.added,
          text: 'Start with the area it changes, like Login.',
        ),
        DiffLine(
          change: DiffLineChange.unchanged,
          text: 'Skip changes to tests and tooling.',
        ),
      ],
    ),
  ),
  requestedBy: GalleryDeviceIds.macStudio,
  requestedAt: galleryToday(14, 4, 40),
  decision: null,
);
