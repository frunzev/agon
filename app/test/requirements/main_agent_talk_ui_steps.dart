import 'package:agent_orchestration/agon/agon_item.dart';

import 'main_agent_page_steps.dart';
import 'main_agent_reading_steps.dart';
import 'main_agent_talk_steps.dart';
import 'main_agent_task_chat_steps.dart';
import 'main_agent_ui_world.dart';
import 'main_agent_work_steps.dart';

List<MainAgentUiStep> listMainAgentTalkSteps() {
  return <MainAgentUiStep>[
    const MainAgentUiStep(
      pattern: 'the task {string} exists',
      handler: saveScenarioTask,
    ),
    const MainAgentUiStep(
      pattern: 'the user tells Agon {string}',
      handler: tellAgonToOpen,
    ),
    const MainAgentUiStep(
      pattern: 'the app opens the task {string}',
      handler: checkOpenTask,
    ),
    const MainAgentUiStep(
      pattern: 'Agon created the task {string}',
      handler: letAgonCreateTask,
    ),
    const MainAgentUiStep(
      pattern: 'the user taps {string} in the chat with Agon',
      handler: tapInAgonChat,
    ),
    const MainAgentUiStep(
      pattern: 'the user set Agon to show as a popup',
      handler: choosePopup,
    ),
    const MainAgentUiStep(
      pattern: 'the user set Agon to show as a panel',
      handler: choosePanel,
    ),
    const MainAgentUiStep(
      pattern: 'the user set Agon to show as both',
      handler: chooseBoth,
    ),
    const MainAgentUiStep(
      pattern: 'the user opens Agon from any section of the app',
      handler: openAgonFromASection,
    ),
    const MainAgentUiStep(
      pattern: 'the chat with Agon shows as a popup over the section',
      handler: checkPopupOnly,
    ),
    const MainAgentUiStep(
      pattern:
          'the chat with Agon shows as a panel to the right of the section',
      handler: checkPanelOnly,
    ),
    const MainAgentUiStep(
      pattern: 'the chat with Agon shows as a popup and a panel to the right',
      handler: checkPopupAndPanel,
    ),
    const MainAgentUiStep(
      pattern: 'the section stays open',
      handler: checkSectionStaysOpen,
    ),
    const MainAgentUiStep(
      pattern: 'the user writes {string} in the popup',
      handler: writeInPopup,
    ),
    const MainAgentUiStep(
      pattern: 'the panel shows {string} too',
      handler: checkBothFramesShow,
    ),
    const MainAgentUiStep(
      pattern: 'the user wrote {string} to Agon',
      handler: writeMessageToAgon,
    ),
    const MainAgentUiStep(
      pattern: 'the user writes {string} to Agon',
      handler: writeMessageToAgon,
    ),
    const MainAgentUiStep(
      pattern: 'the user closes Agon and opens it again',
      handler: closeAndReopenAgon,
    ),
    const MainAgentUiStep(
      pattern: 'the chat still shows {string}',
      handler: checkChatShows,
    ),
    for (final AgonItemKind kind in AgonItemKind.values)
      MainAgentUiStep(
        pattern: 'the user has the ${kind.wireName} {string} open',
        handler: openSavedItem(kind),
      ),
    for (final AgonItemKind kind in AgonItemKind.values)
      MainAgentUiStep(
        pattern: 'Agon reads that the ${kind.wireName} {string} is open',
        handler: checkAgonReadsOpenItem(kind),
      ),
    const MainAgentUiStep(
      pattern: 'the user wrote to Agon with the task {string} open',
      handler: writeWithTaskOpen,
    ),
    const MainAgentUiStep(
      pattern: 'the user opens the workflow {string} and writes to Agon again',
      handler: openWorkflowAndWriteAgain,
    ),
    const MainAgentUiStep(
      pattern: 'the chat shows {string} and nothing about the open page',
      handler: checkOnlyUserWordsShow,
    ),
    const MainAgentUiStep(
      pattern: 'Agon writes to the agent of {string}',
      handler: letAgonWriteToTaskAgent,
    ),
    const MainAgentUiStep(
      pattern: 'the app opens the chat of {string}',
      handler: checkOpenTaskChat,
    ),
    const MainAgentUiStep(
      pattern: 'the user sees the message being typed and sent there',
      handler: checkMessageTypedAndSent,
    ),
    const MainAgentUiStep(
      pattern: 'the user and Agon both wrote to {string}',
      handler: writeAsUserAndAgon,
    ),
    const MainAgentUiStep(
      pattern: 'the user opens the chat of {string}',
      handler: openTaskChat,
    ),
    const MainAgentUiStep(
      pattern: 'each message shows whether the user or Agon wrote it',
      handler: checkMessageAuthors,
    ),
    const MainAgentUiStep(
      pattern: 'the user opens the section {string}',
      handler: openSection,
    ),
    const MainAgentUiStep(
      pattern: 'the section shows no {string} button',
      handler: checkNoButton,
    ),
    for (final AgonItemKind kind in AgonItemKind.values)
      MainAgentUiStep(
        pattern: 'no ${kind.wireName} is saved',
        handler: saveNone(kind),
      ),
    for (final AgonItemKind kind in AgonItemKind.values)
      MainAgentUiStep(
        pattern: 'the section says to ask Agon for a ${kind.wireName}',
        handler: checkAsksAgonFor(kind),
      ),
    const MainAgentUiStep(
      pattern: 'it offers to open the chat with Agon',
      handler: checkOffersAgon,
    ),
    const MainAgentUiStep(
      pattern: 'the user opens the task {string}',
      handler: openRunningTask,
    ),
    const MainAgentUiStep(
      pattern: 'the page shows no {string} and no {string} button',
      handler: checkNoButtons,
    ),
    const MainAgentUiStep(
      pattern: "the user can still write to the task's agent",
      handler: checkUserCanWriteToTaskAgent,
    ),
    for (final AgonItemKind kind in AgonItemKind.values)
      MainAgentUiStep(
        pattern: 'the user opens the page of a saved ${kind.wireName}',
        handler: openPageOf(kind),
      ),
    for (final AgonItemKind kind in AgonItemKind.values)
      MainAgentUiStep(
        pattern: 'the page shows everything saved about the ${kind.wireName}',
        handler: checkPageShowsSaved(kind),
      ),
    const MainAgentUiStep(
      pattern: 'the page has no field to fill in and no edit or delete button',
      handler: checkOnlyForReading,
    ),
    const MainAgentUiStep(
      pattern: 'the user opens any section of the app',
      handler: openFirstSection,
    ),
    const MainAgentUiStep(
      pattern: 'the section offers no drafting with an agent',
      handler: checkNoSectionDrafts,
    ),
    const MainAgentUiStep(
      pattern: 'the workflow pages show no chat of their own',
      handler: checkWorkflowPagesHaveNoChat,
    ),
  ];
}
