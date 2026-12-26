import 'dart:math';

import 'package:agent_orchestration/data/models/app_server_group.dart';
import 'package:agent_orchestration/data/models/approval.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/workspace.dart';

import '../../../support/fixed_clock.dart';
import '../../../support/fakes.dart';
import '../../../support/gallery/gallery_identifiers.dart';
import '../../../support/gallery/gallery_moments.dart';
import '../../../support/gallery/gallery_workspaces.dart';
import '../../../support/random_inputs.dart';

const DeviceId thisWorkspaceDeviceId = GalleryDeviceIds.airLaptop;
const int _largestWorkspaceCount = 4;
const List<DeviceId> _otherServerIds = <DeviceId>[
  GalleryDeviceIds.mainMac,
  GalleryDeviceIds.oldMacbook,
  GalleryDeviceIds.officeServer,
];
const List<String> _patternSamples = <String>[
  '.env',
  'secrets/*.pem',
  '~/.ssh',
  'config/credentials.json',
  'café/clé.txt',
];

final String _longestValidName = 'n' * 40;
final String _tooLongName = 'n' * 41;

typedef SeededWorkspaces = ({
  FakeWorkspaceRepository repository,
  List<Workspace> workspaces,
});

FakeWorkspaceRepository buildWorkspaceRepository({
  required List<Workspace> workspaces,
  required WorkspaceId currentWorkspaceId,
  required AppServerGroup appServerGroup,
}) {
  return FakeWorkspaceRepository(
    workspaces: workspaces,
    currentWorkspaceId: currentWorkspaceId,
    appServerStatus: galleryAppServerStatus,
    appServerGroup: appServerGroup,
    currentDeviceId: thisWorkspaceDeviceId,
    clock: FixedClock(galleryNow),
  );
}

Workspace buildSampleWorkspace(Random random, int index) {
  return Workspace(
    id: WorkspaceId('seeded-workspace-$index'),
    name: 'team-$index',
    appServerAddress: galleryAppServerStatus.address,
    protectedFiles: randomPatterns(random),
    approvalPolicy: pickOne(random, ApprovalPolicy.values),
  );
}

List<Workspace> randomWorkspaces(Random random) {
  final int count = 1 + random.nextInt(_largestWorkspaceCount);
  return <Workspace>[
    for (int index = 0; index < count; index += 1)
      buildSampleWorkspace(random, index),
  ];
}

SeededWorkspaces seedRandomWorkspaces(Random random) {
  final List<Workspace> workspaces = randomWorkspaces(random);
  final FakeWorkspaceRepository repository = buildWorkspaceRepository(
    workspaces: workspaces,
    currentWorkspaceId: pickOne(random, workspaces).id,
    appServerGroup: randomAppServerGroup(random),
  );
  return (repository: repository, workspaces: workspaces);
}

List<String> randomPatterns(Random random) {
  return <String>[
    for (final String pattern in _patternSamples)
      if (random.nextBool()) pattern,
  ];
}

String randomWorkspaceName(Random random) {
  return pickOne(random, <String>[
    'team-${random.nextInt(100)}',
    '  side-${random.nextInt(100)}  ',
    _longestValidName,
    _tooLongName,
    'Has Space',
    'UPPER',
    'under_score',
    'café',
    '',
    randomWordPhrase(random),
    randomText(random),
  ]);
}

List<AppServerMember> _randomOtherMembers(Random random) {
  final List<AppServerMember> members = <AppServerMember>[];
  for (final DeviceId deviceId in _otherServerIds) {
    if (random.nextBool()) {
      final ServerStanding standing = pickOne(random, ServerStanding.values);
      members.add(
        AppServerMember(deviceId: deviceId, standing: standing, copy: null),
      );
    }
  }
  return members;
}

AppServerGroup randomAppServerGroup(Random random) {
  final ThisDeviceStanding standing = pickOne(
    random,
    ThisDeviceStanding.values,
  );
  final List<AppServerMember> members = _randomOtherMembers(random);

  if (standing == ThisDeviceStanding.active) {
    members.add(
      const AppServerMember(
        deviceId: thisWorkspaceDeviceId,
        standing: ServerStanding.active,
        copy: null,
      ),
    );
  }
  if (standing == ThisDeviceStanding.backup) {
    members.add(
      const AppServerMember(
        deviceId: thisWorkspaceDeviceId,
        standing: ServerStanding.backup,
        copy: null,
      ),
    );
  }
  return AppServerGroup(
    members: members,
    canKeepBackup: random.nextInt(4) != 0,
  );
}
