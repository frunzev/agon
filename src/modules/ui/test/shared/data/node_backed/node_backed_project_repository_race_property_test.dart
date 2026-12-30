import 'dart:math';

import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../fakes/support/project_inputs.dart';
import 'support/project_reply_race.dart';
import 'support/random_race_steps.dart';

const int _raceIterations = 10;
const int _longestRace = 12;

enum _RaceStep {
  createProject,
  addRepository,
  updateRepository,
  removeRepository,
  deleteProject,
  addRepositoryElsewhere,
  changeProjectsElsewhere,
  releaseOneReply,
  deliverAnnouncement,
}

typedef _ListedRepository = ({ProjectId projectId, String address});

_ListedRepository? _pickListedRepository(
  Random random,
  ProjectReplyRace race,
) {
  final Project? project = pickListedProject(random, race);
  if (project == null || project.repositories.isEmpty) {
    return null;
  }
  final Repository repository = pickOne(random, project.repositories);
  return (projectId: project.id, address: repository.address);
}

void _addRandomRepository(Random random, ProjectReplyRace race) {
  final Project? project = pickListedProject(random, race);
  if (project == null) {
    return;
  }
  final Repository repository = randomRepositoryAt(
    random,
    randomCanonicalAddress(random),
  );
  race.pendingWork.start(race.projects.addRepository(project.id, repository));
}

void _updateRandomRepository(Random random, ProjectReplyRace race) {
  final _ListedRepository? listed = _pickListedRepository(random, race);
  if (listed == null) {
    return;
  }
  race.pendingWork.start(
    race.projects.updateRepository(
      listed.projectId,
      randomRepositoryAt(random, listed.address),
    ),
  );
}

void _removeRandomRepository(Random random, ProjectReplyRace race) {
  final _ListedRepository? listed = _pickListedRepository(random, race);
  if (listed == null) {
    return;
  }
  race.pendingWork.start(
    race.projects.removeRepository(listed.projectId, listed.address),
  );
}

void _deleteRandomProject(Random random, ProjectReplyRace race) {
  final Project? project = pickListedProject(random, race);
  if (project == null) {
    return;
  }
  race.pendingWork.start(race.projects.deleteProject(project.id));
}

void _takeStep(Random random, ProjectReplyRace race, _RaceStep step) {
  switch (step) {
    case _RaceStep.createProject:
      final ProjectDraft draft = ProjectDraft(
        workspaceId: pickRaceWorkspaceId(random, race),
        name: 'made-${random.nextInt(1000)}',
        repositories: randomDistinctRepositories(random),
        approvalPolicy: null,
      );
      race.pendingWork.start(race.projects.createProject(draft));
    case _RaceStep.addRepository:
      _addRandomRepository(random, race);
    case _RaceStep.updateRepository:
      _updateRandomRepository(random, race);
    case _RaceStep.removeRepository:
      _removeRandomRepository(random, race);
    case _RaceStep.deleteProject:
      _deleteRandomProject(random, race);
    case _RaceStep.addRepositoryElsewhere:
      addRepositoryElsewhere(random, race);
    case _RaceStep.changeProjectsElsewhere:
      changeProjectsElsewhere(random, race);
    case _RaceStep.releaseOneReply:
      race.transport.releaseRandomReply();
    case _RaceStep.deliverAnnouncement:
      deliverWaitingProjectAnnouncement(race);
  }
}

Future<void> _expectRaceEndsLikeAReload(
  Random random,
  List<_RaceStep> steps,
) async {
  for (int i = 0; i < _raceIterations; i += 1) {
    final ProjectReplyRace race = await openProjectReplyRace(random);
    await takeRandomRaceSteps(
      random,
      race: race,
      steps: steps,
      longestRace: _longestRace,
      takeStep: _takeStep,
    );

    final List<String> shown = await finishProjectReplyRace(race);
    expect(
      shown,
      await reloadProjectsFrom(race.node.channel, race.workspaces),
    );
    closeProjectReplyRace(race);
  }
}

void main() {
  test('test_node_backed_project_repository_add_repository_property_late_'
      'replies_end_like_a_reload', () async {
    await _expectRaceEndsLikeAReload(seededRandom(80751), const <_RaceStep>[
      _RaceStep.addRepository,
      _RaceStep.addRepositoryElsewhere,
      _RaceStep.releaseOneReply,
      _RaceStep.deliverAnnouncement,
    ]);
  });

  test('test_node_backed_project_repository_update_repository_property_late_'
      'replies_end_like_a_reload', () async {
    await _expectRaceEndsLikeAReload(seededRandom(80754), const <_RaceStep>[
      _RaceStep.updateRepository,
      _RaceStep.addRepository,
      _RaceStep.addRepositoryElsewhere,
      _RaceStep.releaseOneReply,
      _RaceStep.deliverAnnouncement,
    ]);
  });

  test('test_node_backed_project_repository_remove_repository_property_late_'
      'replies_end_like_a_reload', () async {
    await _expectRaceEndsLikeAReload(seededRandom(80752), const <_RaceStep>[
      _RaceStep.removeRepository,
      _RaceStep.addRepository,
      _RaceStep.addRepositoryElsewhere,
      _RaceStep.releaseOneReply,
      _RaceStep.deliverAnnouncement,
    ]);
  });

  test('test_node_backed_project_repository_load_property_any_interleaving_'
      'ends_like_a_reload', () async {
    await _expectRaceEndsLikeAReload(seededRandom(80753), _RaceStep.values);
  });
}
