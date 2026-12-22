import 'package:agent_orchestration/data/gallery/gallery_moments.dart';
import 'package:agent_orchestration/data/gallery/gallery_workflows.dart';
import 'package:agent_orchestration/data/models/approval.dart';
import 'package:agent_orchestration/data/models/device.dart';
import 'package:agent_orchestration/presentation/device_names.dart';
import 'package:agent_orchestration/screens/approvals/approval_dialog.dart';

import 'random_approval_requests.dart';

ApprovalDialog buildGalleryApprovalDialog({
  required ApprovalAction action,
  required Device requester,
  required String? runLabel,
  required String askedBy,
  required DeviceNames deviceNames,
}) {
  return ApprovalDialog(
    request: buildPendingApproval(
      action: action,
      requestedBy: requester.id,
      requestedAt: galleryNow,
    ),
    runLabel: runLabel,
    askedBy: askedBy,
    workflows: galleryWorkflows,
    deviceNames: deviceNames,
  );
}
