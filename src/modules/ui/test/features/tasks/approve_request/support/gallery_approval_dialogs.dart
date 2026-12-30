import 'package:agent_orchestration/features/tasks/approve_request/approval_dialog.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/presentation/device_names.dart';

import '../../../../support/gallery/gallery_moments.dart';
import '../../../../support/gallery/gallery_workflows.dart';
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
