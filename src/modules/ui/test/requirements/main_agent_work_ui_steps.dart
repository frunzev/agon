import 'package:agent_orchestration/shared/agon/agon_item.dart';

import 'main_agent_ui_world.dart';
import 'main_agent_work_steps.dart';
import 'main_agent_workflow_steps.dart';

List<MainAgentUiStep> listMainAgentWorkSteps() {
  return <MainAgentUiStep>[
    const MainAgentUiStep(
      pattern: 'the user is in the section {string}',
      handler: openSection,
    ),
    for (final AgonItemKind kind in AgonItemKind.values)
      MainAgentUiStep(
        pattern: 'Agon starts creating a ${kind.wireName}',
        handler: startCreating(kind),
      ),
    const MainAgentUiStep(
      pattern: 'the app opens the section {string}',
      handler: checkOpenSection,
    ),
    for (final AgonItemKind kind in AgonItemKind.values)
      MainAgentUiStep(
        pattern: 'the app opens the page of the new ${kind.wireName}',
        handler: checkNewItemPage(kind),
      ),
    const MainAgentUiStep(
      pattern: 'Agon has the page of a new task open',
      handler: openEmptyApp,
    ),
    const MainAgentUiStep(
      pattern: 'Agon writes the title {string}',
      handler: writeTitle,
    ),
    const MainAgentUiStep(
      pattern: 'the user sees {string} being typed as the title',
      handler: checkTitleBeingTyped,
    ),
    const MainAgentUiStep(
      pattern: 'Agon chooses the project {string}',
      handler: chooseProject,
    ),
    const MainAgentUiStep(
      pattern: 'the page shows the project {string}',
      handler: checkProjectShown,
    ),
    const MainAgentUiStep(
      pattern: 'Agon has the page of a new workflow open',
      handler: openNewWorkflow,
    ),
    const MainAgentUiStep(
      pattern: 'Agon adds the step {string} and then the step {string}',
      handler: addTwoSteps,
    ),
    const MainAgentUiStep(
      pattern: 'the diagram shows {string} and then {string} being added',
      handler: checkStepsAppearInOrder,
    ),
    const MainAgentUiStep(
      pattern: 'the diagram marks {string} and later {string} as being added',
      handler: checkStepsMarkedInOrder,
    ),
    const MainAgentUiStep(
      pattern: 'no step is marked when Agon is done',
      handler: checkNoStepMarkedAtTheEnd,
    ),
    const MainAgentUiStep(
      pattern: 'the user told Agon {string}',
      handler: tellAgonToBuild,
    ),
    const MainAgentUiStep(
      pattern: 'Agon opened a new empty workflow in the section {string}',
      handler: checkEmptyWorkflowPage,
    ),
    const MainAgentUiStep(
      pattern: 'Agon adds the step {string} and later the step {string}',
      handler: addStepsWhileTalking,
    ),
    const MainAgentUiStep(
      pattern: 'the page stays open and shows {string} and then {string}',
      handler: checkPageShowsSteps,
    ),
    const MainAgentUiStep(
      pattern: 'no workflow is saved until Agon finishes it',
      handler: checkWorkflowSavedOnlyAtTheEnd,
    ),
    const MainAgentUiStep(
      pattern: 'Agon wrote everything for the task {string}',
      handler: writeWholeTask,
    ),
    const MainAgentUiStep(pattern: 'Agon saves it', handler: letAgonSave),
    const MainAgentUiStep(
      pattern: 'the page shows {string} as saved',
      handler: checkSavedTaskPage,
    ),
    const MainAgentUiStep(
      pattern: 'the task list shows {string}',
      handler: checkTaskListShows,
    ),
    const MainAgentUiStep(
      pattern: 'the chat with Agon is open',
      handler: openAgonChat,
    ),
    const MainAgentUiStep(
      pattern: 'Agon opens the page of a new task',
      handler: openNewTaskPage,
    ),
    const MainAgentUiStep(
      pattern: 'the chat with Agon stays open',
      handler: checkChatStaysOpen,
    ),
    const MainAgentUiStep(
      pattern: 'it does not cover the text being written',
      handler: checkChatCoversNoText,
    ),
  ];
}
