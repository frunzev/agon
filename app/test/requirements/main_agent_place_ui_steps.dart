import 'package:agent_orchestration/data/models/agon_placement.dart';

import 'main_agent_place_steps.dart';
import 'main_agent_ui_world.dart';

List<MainAgentUiStep> listMainAgentPlaceSteps() {
  return <MainAgentUiStep>[
    const MainAgentUiStep(
      pattern: 'the chat with Agon is closed',
      handler: closeAgonChat,
    ),
    const MainAgentUiStep(
      pattern: 'a message box to Agon is at the bottom of the section',
      handler: checkBoxAtBottom,
    ),
    const MainAgentUiStep(
      pattern: 'it says that Agon sees {string}',
      handler: checkShownPlace,
    ),
    MainAgentUiStep(
      pattern: 'the user set Agon to show at the bottom',
      handler: choosePlacement(AgonPlacement.bottom),
    ),
    MainAgentUiStep(
      pattern: 'the user set Agon to show as a popup',
      handler: choosePlacement(AgonPlacement.popup),
    ),
    MainAgentUiStep(
      pattern: 'the user set Agon to show on the right',
      handler: choosePlacement(AgonPlacement.panel),
    ),
    const MainAgentUiStep(
      pattern: 'the user writes to Agon from any section of the app',
      handler: writeFromASection,
    ),
    const MainAgentUiStep(
      pattern: 'the chat with Agon shows above the message box at the bottom',
      handler: checkChatAboveBox,
    ),
    const MainAgentUiStep(
      pattern: 'the chat with Agon shows in a popup over the section',
      handler: checkPopup,
    ),
    const MainAgentUiStep(
      pattern:
          'the chat with Agon shows in a panel to the right of the section',
      handler: checkPanel,
    ),
    const MainAgentUiStep(
      pattern: 'the section stays open',
      handler: checkSectionStaysOpen,
    ),
    const MainAgentUiStep(
      pattern: 'the user closes the app and opens it again',
      handler: reopenApp,
    ),
    const MainAgentUiStep(
      pattern: 'the chat with Agon shows on the right',
      handler: checkPanel,
    ),
    const MainAgentUiStep(
      pattern: 'the user starts a new chat with Agon',
      handler: startNewChat,
    ),
    const MainAgentUiStep(
      pattern: 'the chat is empty',
      handler: checkChatIsEmpty,
    ),
    const MainAgentUiStep(
      pattern: 'the message box to Agon stays ready',
      handler: checkBoxIsReady,
    ),
    const MainAgentUiStep(
      pattern: 'the user closes Agon and opens it again',
      handler: closeAndReopenAgon,
    ),
  ];
}
