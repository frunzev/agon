import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/gallery/gallery_identifiers.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/screens/workflow_builder/workflow_diagram_editor.dart';

import '../../support/workflow_repositories.dart';

const WorkflowId editorWorkflowId = GalleryWorkflowIds.featurePipeline;

final class EditorBench {
  EditorBench()
    : repository = buildGalleryWorkflowRepository(),
      editor = WorkflowDiagramEditor(
        workflowRepository: buildGalleryWorkflowRepository(),
        workflowId: editorWorkflowId,
      );

  EditorBench.sharing(this.repository)
    : editor = WorkflowDiagramEditor(
        workflowRepository: repository,
        workflowId: editorWorkflowId,
      );

  final FakeWorkflowRepository repository;
  final WorkflowDiagramEditor editor;

  Workflow read() => repository.findWorkflow(editorWorkflowId);
}

EditorBench openEditorBench() {
  return EditorBench.sharing(buildGalleryWorkflowRepository());
}
