const String runnersFeatureFile = 'runners.feature';
const String machineRolesFeatureFile = 'machine-roles.feature';
const String machineCommunicationFeatureFile = 'machine-communication.feature';
const String secureByDefaultFeatureFile = 'secure-by-default.feature';
const String workflowsFeatureFile = 'workflows.feature';
const String mainAgentFeatureFile = 'main-agent.feature';
const String agentChoiceFeatureFile = 'agent-choice.feature';
const String appearanceFeatureFile = 'appearance.feature';
const String tasksFeatureFile = 'tasks.feature';
const String notificationsFeatureFile = 'notifications.feature';
const String taskWindowFeatureFile = 'task-window.feature';
const String projectsFeatureFile = 'projects.feature';
const String projectFilesFeatureFile = 'project-files.feature';
const String hiddenFilesFeatureFile = 'hidden-files.feature';
const String uiTag = '@ui';

const List<(String, String)> boundFeatureTags = <(String, String)>[
  (runnersFeatureFile, uiTag),
  (machineRolesFeatureFile, uiTag),
  (machineCommunicationFeatureFile, uiTag),
  (secureByDefaultFeatureFile, uiTag),
  (workflowsFeatureFile, uiTag),
  (mainAgentFeatureFile, uiTag),
  (agentChoiceFeatureFile, uiTag),
  (appearanceFeatureFile, uiTag),
  (tasksFeatureFile, uiTag),
  (notificationsFeatureFile, uiTag),
  (taskWindowFeatureFile, uiTag),
  (projectsFeatureFile, uiTag),
  (projectFilesFeatureFile, uiTag),
  (hiddenFilesFeatureFile, uiTag),
];

const List<(String, String)> notYetBuiltScenarios = <(String, String)>[
  (
    notificationsFeatureFile,
    'A client is notified when the app server is out',
  ),
  (
    notificationsFeatureFile,
    'The notification shows while the app is in the background',
  ),
  (notificationsFeatureFile, 'Opening the notification shows the paused task'),
  (notificationsFeatureFile, 'Opening the notification shows the approval'),
  (
    notificationsFeatureFile,
    'Deciding on one client clears the notification on the others',
  ),
  (
    taskWindowFeatureFile,
    'One click opens what belongs to the task '
        '(Terminal, a terminal in its folder beside the chat)',
  ),
  (
    taskWindowFeatureFile,
    'Removed and added lines show with signs, colors and numbers',
  ),
  (taskWindowFeatureFile, 'The task window lists every file changed so far'),
  (
    taskWindowFeatureFile,
    'Each agent action reads as one plain sentence '
        '(Grep "fn login" in "src", Searched src for fn login)',
  ),
  (taskWindowFeatureFile, 'The chat shows when the agent has read a message'),
  (
    taskWindowFeatureFile,
    "Typing a slash lists the commands of the chat's agent",
  ),
  (
    projectFilesFeatureFile,
    'A folder on this computer opens before any task has run',
  ),
  (
    projectFilesFeatureFile,
    'A folder whose computer is off names that computer',
  ),
  (projectFilesFeatureFile, 'A file the agent opens shows in a side panel'),
];

const List<String> notYetBoundFeatures = <String>[
  'approvals.feature',
  'backups.feature',
  'jobs.feature',
  'skills.feature',
  'terminal.feature',
];
