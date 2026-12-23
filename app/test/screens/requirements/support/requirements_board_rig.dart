import 'dart:math';

import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/project.dart';
import 'package:agent_orchestration/data/models/repository_files.dart';
import 'package:agent_orchestration/screens/requirements/requirements_board.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/widget_harness.dart';
import '../../files/files_screen_repositories.dart';
import '../../support/planned_refusal.dart';
import 'random_requirements.dart';
import 'scripted_requirement_review_repository.dart';

const ProjectId boardProjectId = ProjectId('board-project');
const String loadingText = 'Reading the requirements…';
const String _defaultBranch = 'main';

final class RequirementsBoardRig {
  RequirementsBoardRig(this.samplesByAddress)
    : files = ScreenFileRepository(buildRequirementFiles(samplesByAddress));

  final Map<String, List<RequirementSample>> samplesByAddress;
  final ScreenFileRepository files;
  final ScriptedRequirementReviewRepository reviews =
      ScriptedRequirementReviewRepository();
  final PlannedRefusal sendRefusal = PlannedRefusal();
  final List<String> sentMessages = <String>[];

  List<String> get addresses => samplesByAddress.keys.toList();

  Future<void> _send(String text) {
    return sendRefusal.refuseOr(() async => sentMessages.add(text));
  }

  Future<void> pump(
    WidgetTester tester, {
    required double width,
    required List<String> addresses,
  }) async {
    await pumpScrollableAtWidth(
      tester,
      width: width,
      child: RequirementsBoard(
        project: buildBoardProject(addresses),
        fileRepository: files,
        requirementReviewRepository: reviews,
        onSendToAgent: _send,
      ),
    );
    await settleBoard(tester);
  }
}

FakeFileRepository buildRequirementFiles(
  Map<String, List<RequirementSample>> samplesByAddress,
) {
  return FakeFileRepository(
    sources: <String, RepositoryFileSource>{
      for (final String address in samplesByAddress.keys)
        address: buildRunnerSource(const <String>[_defaultBranch]),
    },
    files: <FakeRepositoryFile>[
      for (final MapEntry<String, List<RequirementSample>> entry
          in samplesByAddress.entries)
        ...writeRequirementFiles(address: entry.key, samples: entry.value),
    ],
  );
}

FilesFromRunner buildRunnerSource(List<String> branches) {
  return FilesFromRunner(
    runnerId: const DeviceId('runner'),
    runnerName: 'runner',
    branches: branches,
    taskBranches: const <String>[],
  );
}

Project buildBoardProject(List<String> addresses) {
  return Project(
    id: boardProjectId,
    workspaceId: const WorkspaceId('workspace'),
    name: 'board',
    repositories: <Repository>[
      for (final String address in addresses)
        Repository(
          address: address,
          defaultBranch: _defaultBranch,
          agentAccess: AgentAccess.readOnly,
        ),
    ],
    approvalPolicy: null,
  );
}

RequirementsBoardRig randomBoardRig(
  Random random, {
  required int repositoryCount,
}) {
  return RequirementsBoardRig(<String, List<RequirementSample>>{
    for (int i = 0; i < repositoryCount; i += 1)
      'github.com/acme/repo$i': randomRequirementSamples(random),
  });
}

double randomBoardWidth(Random random) {
  return randomWidth(random, least: narrowestWidth, most: widestWidth);
}

Future<RequirementsBoardRig> openRandomBoard(
  WidgetTester tester,
  Random random, {
  required int repositoryCount,
}) async {
  final RequirementsBoardRig rig = randomBoardRig(
    random,
    repositoryCount: repositoryCount,
  );
  await closeBoard(tester);
  await rig.pump(
    tester,
    width: randomBoardWidth(random),
    addresses: rig.addresses,
  );
  return rig;
}

Future<void> settleBoard(WidgetTester tester) async {
  await tester.pump(const Duration(seconds: 1));
  await tester.pump(const Duration(seconds: 1));
}

Future<void> closeBoard(WidgetTester tester) async {
  await tester.pumpWidget(const SizedBox.shrink());
  await settleBoard(tester);
}
