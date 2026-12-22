import 'dart:math';

import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/workflow.dart';

import '../../../support/random_inputs.dart';
import 'workflow_inputs.dart';

typedef StoredWorkflowPick = ({
  FakeWorkflowRepository repository,
  Workflow stored,
});

typedef StoredWorkflowState = ({
  FakeWorkflowRepository repository,
  Workflow stored,
  SignatureState signatureState,
});

StoredWorkflowPick? pickRandomStoredWorkflow(Random random) {
  final SeededWorkflows? seeded = seedRandomWorkflows(random);
  if (seeded == null) {
    return null;
  }
  final FakeWorkflowRepository repository = seeded.repository;
  final Workflow stored = pickOne(random, repository.listWorkflows());
  return (repository: repository, stored: stored);
}

StoredWorkflowState? pickRandomStoredWorkflowState(Random random) {
  final StoredWorkflowPick? picked = pickRandomStoredWorkflow(random);
  if (picked == null) {
    return null;
  }
  final SignatureState signatureState = readSignatureState(
    picked.repository,
    picked.stored.id,
  );
  return (
    repository: picked.repository,
    stored: picked.stored,
    signatureState: signatureState,
  );
}
