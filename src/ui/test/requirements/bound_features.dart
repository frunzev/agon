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
const String terminalFeatureFile = 'terminal.feature';
const String approvalsFeatureFile = 'approvals.feature';
const String backupsFeatureFile = 'backups.feature';
const String jobsFeatureFile = 'jobs.feature';
const String skillsFeatureFile = 'skills.feature';
const String agonOnTheDesktopFeatureFile = 'agon-on-the-desktop.feature';
const String rulesFeatureFile = 'rules.feature';
const String requirementsPageFeatureFile = 'requirements-page.feature';
const String settingsFeatureFile = 'settings.feature';
const String windowsFeatureFile = 'windows.feature';
const String moreFeatureFile = 'more.feature';
const String pairingFeatureFile = 'pairing.feature';
const String pagesFeatureFile = 'pages.feature';
const String createWorkspaceFeatureFile = 'create_workspace.feature';
const String chooseDevicesFeatureFile = 'choose_devices.feature';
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
  (terminalFeatureFile, uiTag),
  (approvalsFeatureFile, uiTag),
  (backupsFeatureFile, uiTag),
  (jobsFeatureFile, uiTag),
  (skillsFeatureFile, uiTag),
  (agonOnTheDesktopFeatureFile, uiTag),
  (rulesFeatureFile, uiTag),
  (requirementsPageFeatureFile, uiTag),
  (settingsFeatureFile, uiTag),
  (windowsFeatureFile, uiTag),
  (moreFeatureFile, uiTag),
  (pairingFeatureFile, uiTag),
  (pagesFeatureFile, uiTag),
];

typedef MovedRule = ({String runnerFile, String file, String rule});

const List<MovedRule> movedRules = <MovedRule>[
  (
    runnerFile: machineRolesFeatureFile,
    file: chooseDevicesFeatureFile,
    rule: 'A user chooses which devices a workspace uses',
  ),
  (
    runnerFile: mainAgentFeatureFile,
    file: createWorkspaceFeatureFile,
    rule: 'Agon can create, edit and delete anything in the app',
  ),
  (
    runnerFile: mainAgentFeatureFile,
    file: createWorkspaceFeatureFile,
    rule:
        'The user changes the workspace by hand and creates one through Agon',
  ),
  (
    runnerFile: moreFeatureFile,
    file: createWorkspaceFeatureFile,
    rule: 'A phone opens every section without a tab of its own from More',
  ),
];
