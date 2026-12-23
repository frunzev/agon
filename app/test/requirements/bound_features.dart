const String runnersFeatureFile = 'runners.feature';
const String machineRolesFeatureFile = 'machine-roles.feature';
const String machineCommunicationFeatureFile = 'machine-communication.feature';
const String secureByDefaultFeatureFile = 'secure-by-default.feature';
const String workflowsFeatureFile = 'workflows.feature';
const String mainAgentFeatureFile = 'main-agent.feature';
const String uiTag = '@ui';

const List<(String, String)> boundFeatureTags = <(String, String)>[
  (runnersFeatureFile, uiTag),
  (machineRolesFeatureFile, uiTag),
  (machineCommunicationFeatureFile, uiTag),
  (secureByDefaultFeatureFile, uiTag),
  (workflowsFeatureFile, uiTag),
  (mainAgentFeatureFile, uiTag),
];

const List<String> notYetBoundFeatures = <String>[
  'approvals.feature',
  'backups.feature',
  'jobs.feature',
  'notifications.feature',
  'project-files.feature',
  'skills.feature',
  'task-window.feature',
  'terminal.feature',
];
