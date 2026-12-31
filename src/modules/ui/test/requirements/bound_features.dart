const String runAgentFeatureFile = 'run_agent.feature';
const String machineRolesFeatureFile = 'change_role.feature';
const String machineCommunicationFeatureFile = 'connect_devices.feature';
const String secureByDefaultFeatureFile = 'secure-by-default.feature';
const String workflowsFeatureFile = 'design_workflow.feature';
const String mainAgentFeatureFile = 'talk_with_agon.feature';
const String agentChoiceFeatureFile = 'choose_agent.feature';
const String appearanceFeatureFile = 'appearance.feature';
const String tasksFeatureFile = 'start_task.feature';
const String notificationsFeatureFile = 'notifications.feature';
const String taskWindowFeatureFile = 'run_task.feature';
const String projectFilesFeatureFile = 'browse_files.feature';
const String hiddenFilesFeatureFile = 'hide_files.feature';
const String terminalFeatureFile = 'use_terminal.feature';
const String approvalsFeatureFile = 'approve_request.feature';
const String confirmWorkFeatureFile = 'confirm_work.feature';
const String backupsFeatureFile = 'keep_backup.feature';
const String jobsFeatureFile = 'repeat_as_job.feature';
const String skillsFeatureFile = 'edit_skills.feature';
const String agonOnTheDesktopFeatureFile = 'agon-on-the-desktop.feature';
const String rulesFeatureFile = 'edit_rules.feature';
const String requirementsPageFeatureFile = 'review_requirements.feature';
const String settingsFeatureFile = 'settings.feature';
const String windowsFeatureFile = 'windows.feature';
const String moreFeatureFile = 'more.feature';
const String pairingFeatureFile = 'pair_device.feature';
const String pagesFeatureFile = 'pages.feature';
const String createWorkspaceFeatureFile = 'create_workspace.feature';
const String chooseDevicesFeatureFile = 'choose_devices.feature';
const String connectAgentFeatureFile = 'connect_agent.feature';
const String revokeDeviceFeatureFile = 'revoke_device.feature';
const String addProjectFeatureFile = 'add_project.feature';
const String pushChangesFeatureFile = 'push_changes.feature';
const String answerQuestionFeatureFile = 'answer_question.feature';
const String signWorkflowFeatureFile = 'sign_workflow.feature';
const String uiTag = '@ui';

const List<(String, String)> boundFeatureTags = <(String, String)>[
  (runAgentFeatureFile, uiTag),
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
  (addProjectFeatureFile, uiTag),
  (projectFilesFeatureFile, uiTag),
  (hiddenFilesFeatureFile, uiTag),
  (terminalFeatureFile, uiTag),
  (approvalsFeatureFile, uiTag),
  (confirmWorkFeatureFile, uiTag),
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

const List<(String, String, String)> boundRules = <(String, String, String)>[
  (
    machineRolesFeatureFile,
    chooseDevicesFeatureFile,
    'A user chooses which devices a workspace uses',
  ),
  (
    mainAgentFeatureFile,
    createWorkspaceFeatureFile,
    'Agon can create, edit and delete anything in the app',
  ),
  (
    mainAgentFeatureFile,
    createWorkspaceFeatureFile,
    'The user changes the workspace by hand and creates one through Agon',
  ),
  (
    moreFeatureFile,
    createWorkspaceFeatureFile,
    'A phone opens every section without a tab of its own from More',
  ),
  (
    agentChoiceFeatureFile,
    connectAgentFeatureFile,
    'A user sees which agents are added and adds the others',
  ),
  (
    agentChoiceFeatureFile,
    connectAgentFeatureFile,
    'A user can add several subscriptions of the same agent',
  ),
  (
    agentChoiceFeatureFile,
    connectAgentFeatureFile,
    'A user connects Claude Code for the agents that run in the sandbox',
  ),
  (
    agentChoiceFeatureFile,
    connectAgentFeatureFile,
    'With the sandbox on, agents and their logins exist only inside it',
  ),
  (
    machineRolesFeatureFile,
    revokeDeviceFeatureFile,
    'A device is revoked only after the user confirms it',
  ),
  (
    machineRolesFeatureFile,
    revokeDeviceFeatureFile,
    'Devices that a revoked device let in can go with it',
  ),
  (
    mainAgentFeatureFile,
    addProjectFeatureFile,
    'Agon can create, edit and delete anything in the app',
  ),
  (
    approvalsFeatureFile,
    pushChangesFeatureFile,
    'Agents push only to the repos they may push to',
  ),
  (
    approvalsFeatureFile,
    answerQuestionFeatureFile,
    "A user answers an agent's question on the Approvals page",
  ),
  (
    workflowsFeatureFile,
    signWorkflowFeatureFile,
    'A changed workflow runs as it was last signed',
  ),
  (
    workflowsFeatureFile,
    signWorkflowFeatureFile,
    'A changed workflow waits on Approvals until the user signs it',
  ),
  (
    workflowsFeatureFile,
    signWorkflowFeatureFile,
    'A user signs, discards and starts a workflow on its page',
  ),
  (
    workflowsFeatureFile,
    signWorkflowFeatureFile,
    'A workflow is signed and started as its page shows it',
  ),
  (runAgentFeatureFile, pairingFeatureFile, 'A user can connect many runners'),
  (
    runAgentFeatureFile,
    taskWindowFeatureFile,
    'Many tasks run at the same time on many runners',
  ),
  (
    runAgentFeatureFile,
    taskWindowFeatureFile,
    "When a runner dies, its agent's work continues on another runner",
  ),
  (
    runAgentFeatureFile,
    taskWindowFeatureFile,
    'A user decides which work a runner takes',
  ),
  (
    runAgentFeatureFile,
    machineCommunicationFeatureFile,
    'A user is told when the app server cannot be reached',
  ),
  (
    addProjectFeatureFile,
    rulesFeatureFile,
    'A project has its own page of rules',
  ),
  (
    addProjectFeatureFile,
    rulesFeatureFile,
    'A rule leads back to the list it was opened from',
  ),
  (
    addProjectFeatureFile,
    rulesFeatureFile,
    'A project shows only the rules it uses',
  ),
  (
    settingsFeatureFile,
    approvalsFeatureFile,
    'The user decides for each workspace whether agents ask first',
  ),
  (
    settingsFeatureFile,
    machineCommunicationFeatureFile,
    'The user decides what others may do on this computer',
  ),
];

bool isRunElsewhere(String fileName, String ruleName) {
  return boundRules.any(
    ((String, String, String) bound) =>
        bound.$2 == fileName && bound.$3 == ruleName,
  );
}
