import 'package:agent_orchestration/features/agents/shared/scope_text.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_command_list.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_item_writing.dart';
import 'package:agent_orchestration/features/projects/api.dart';
import 'package:agent_orchestration/features/workflows/api.dart';
import 'package:agent_orchestration/shared/agon/agon_item.dart';
import 'package:agent_orchestration/shared/agon/agon_work.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/library_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/schedule_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/task_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/workflow_values.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/agon_action.dart';
import 'package:agent_orchestration/shared/data/models/drafted_work.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/library.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/data/models/scope.dart';
import 'package:agent_orchestration/shared/parts/scope_catalog_lookup.dart';
import 'package:agent_orchestration/shared/presentation/project_names.dart';
import 'package:agent_orchestration/shared/presentation/work_fields.dart';

const String _creatingOpening = 'create_';
const String _itemSeparator = ', ';

AgonWork readAgonWork({
  required AgonAction action,
  required AgonItemKind kind,
  required AppDependencies dependencies,
}) {
  final JsonObject arguments = action.arguments;
  switch (kind) {
    case AgonItemKind.task:
    case AgonItemKind.job:
      return _describe(action, kind, _readTaskFields(arguments, dependencies));
    case AgonItemKind.project:
      return _describe(
        action,
        kind,
        _readProjectFields(arguments, dependencies),
      );
    case AgonItemKind.workflow:
      return _readWorkflow(action);
    case AgonItemKind.skill:
      return _describe(
        action,
        kind,
        _readSkillFields(arguments, dependencies),
      );
    case AgonItemKind.rule:
      return _describe(action, kind, _readRuleFields(arguments, dependencies));
  }
}

String _describeHeading(AgonAction action, AgonItemKind kind) {
  final bool isNew =
      action.name == '$_creatingOpening${kind.wireName}' ||
      action.name == draftWorkflowCommand;
  return isNew ? 'New ${kind.wireName}' : 'Changing a ${kind.wireName}';
}

AgonWork _describe(
  AgonAction action,
  AgonItemKind kind,
  List<ItemField> fields,
) {
  return AgonWork(
    kind: kind,
    heading: _describeHeading(action, kind),
    fields: fields,
    steps: const <WorkflowAgent>[],
    connections: const <AgentConnection>[],
  );
}

List<ItemField> _readTaskFields(
  JsonObject arguments,
  AppDependencies dependencies,
) {
  final DraftedWork work = readField(
    arguments,
    'task',
    (Object? json) => readDraftedWorkFields(decodeObject(json)),
  );
  final WorkFieldWriter writer = WorkFieldWriter(
    projectRepository: dependencies.projectRepository,
    workflowRepository: dependencies.workflowRepository,
    deviceRepository: dependencies.deviceRepository,
  );

  return <ItemField>[
    ItemField(label: 'Title', text: work.title),
    ...writer.describeWork(
      projectId: work.projectId,
      doer: work.doer,
      runsOn: work.runsOn,
      agentPlace: work.agentPlace,
      schedule: readOptionalField(arguments, 'schedule', decodeSchedule),
    ),
    if (work.details.isNotEmpty)
      ItemField(label: 'Details', text: work.details),
  ];
}

List<ItemField> _describeRepository(Repository repository) {
  return <ItemField>[
    ItemField(label: 'Repo', text: repository.address),
    ItemField(label: 'Branch', text: repository.defaultBranch),
    ItemField(
      label: 'Agents can',
      text: describeAgentAccess(repository.agentAccess),
    ),
  ];
}

List<ItemField> _readProjectFields(
  JsonObject arguments,
  AppDependencies dependencies,
) {
  final String? newName = readOptionalField(arguments, 'name', decodeText);
  final String name =
      newName ??
      describeProjectName(
        projectRepository: dependencies.projectRepository,
        projectId: ProjectId(readField(arguments, 'project_id', decodeText)),
      );
  final Object? addedRepository = arguments['repository'];
  final List<Repository> repositories = <Repository>[
    if (arguments.containsKey('repositories'))
      ...readListField(arguments, 'repositories', readRepository),
    if (addedRepository != null) readRepository(addedRepository),
  ];
  final String? removedAddress = readOptionalField(
    arguments,
    'address',
    decodeText,
  );

  return <ItemField>[
    ItemField(label: 'Name', text: name),
    for (final Repository repository in repositories)
      ..._describeRepository(repository),
    if (removedAddress != null)
      ItemField(label: 'Repo to remove', text: removedAddress),
  ];
}

AgonWork _readWorkflow(AgonAction action) {
  final JsonObject workflow = decodeObject(
    action.arguments['workflow'] ?? action.arguments,
  );
  final String? name = readOptionalField(workflow, 'name', decodeText);

  return AgonWork(
    kind: AgonItemKind.workflow,
    heading: _describeHeading(action, AgonItemKind.workflow),
    fields: <ItemField>[
      if (name != null) ItemField(label: 'Name', text: name),
    ],
    steps: placeStepsInColumn(
      readListField(workflow, 'agents', decodeWorkflowAgent),
      nodeHeight: CanvasMetrics.nodeHeight,
    ),
    connections: readListField(workflow, 'connections', decodeAgentConnection),
  );
}

List<ItemField> _readSkillFields(
  JsonObject arguments,
  AppDependencies dependencies,
) {
  final SkillDraft skill = readSkillDraftFields(arguments);
  return <ItemField>[
    ItemField(label: 'Name', text: skill.name),
    ItemField(label: 'Summary', text: skill.summary),
    ItemField(label: 'Instructions', text: skill.instructions),
    _describeScopeField(skill.scope, dependencies),
    ItemField(label: 'When agents use it', text: skill.usage.label),
  ];
}

List<ItemField> _readRuleFields(
  JsonObject arguments,
  AppDependencies dependencies,
) {
  final RuleDraft rule = readRuleDraftFields(arguments);
  return <ItemField>[
    ItemField(label: 'Title', text: rule.title),
    ItemField(label: 'Details', text: rule.details),
    _describeScopeField(rule.scope, dependencies),
  ];
}

ItemField _describeScopeField(Scope scope, AppDependencies dependencies) {
  final List<String> places = describeScopeChips(
    scope,
    collectScopeCatalog(
      workspaceRepository: dependencies.workspaceRepository,
      projectRepository: dependencies.projectRepository,
    ),
  );
  return ItemField(label: 'Applies to', text: places.join(_itemSeparator));
}

AgonWork readSavedWorkflow(AgonAction action, AppDependencies dependencies) {
  final JsonObject changedWorkflow = readField(
    action.arguments,
    AgonItemKind.workflow.wireName,
    decodeObject,
  );
  final Workflow workflow = dependencies.workflowRepository.findWorkflow(
    WorkflowId(readField(changedWorkflow, 'id', decodeText)),
  );
  return AgonWork(
    kind: AgonItemKind.workflow,
    heading: 'Changing a workflow',
    fields: <ItemField>[ItemField(label: 'Name', text: workflow.name)],
    steps: placeStepsInColumn(
      workflow.agents,
      nodeHeight: CanvasMetrics.nodeHeight,
    ),
    connections: workflow.connections,
  );
}
