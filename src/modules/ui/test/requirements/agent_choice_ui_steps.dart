import 'agent_choice_line_steps.dart';
import 'agent_choice_steps.dart';
import 'agent_connection_ui_steps.dart';
import 'agent_login_ui_steps.dart';
import 'agent_runner_choice_steps.dart';
import 'agent_settings_steps.dart';
import 'agent_subscription_place_steps.dart';
import 'agent_subscription_steps.dart';
import 'main_agent_ui_world.dart';
import 'sandbox_switch_ui_steps.dart';

List<MainAgentUiStep> listAgentChoiceSteps() {
  return <MainAgentUiStep>[
    ...agentSettingsSteps,
    ...agentSubscriptionSteps,
    ...agentSubscriptionPlaceSteps,
    ...agentChoiceLineSteps,
    ...agentConnectionSteps,
    ...agentLoginSteps,
    ...sandboxSwitchSteps,
    const MainAgentUiStep(
      pattern: '{string} is added to this workspace',
      handler: addAgent,
    ),
    const MainAgentUiStep(
      pattern: 'the user chooses {string} in the message box',
      handler: chooseAgent,
    ),
    const MainAgentUiStep(
      pattern: 'the box offers only models of {string}',
      handler: checkOnlyModelsOf,
    ),
    const MainAgentUiStep(
      pattern: 'the box offers only effort levels {string} knows',
      handler: checkOnlyEffortsOf,
    ),
    const MainAgentUiStep(
      pattern: "the user chose {string} and {string} in Agon's message box",
      handler: chooseModelAndEffort,
    ),
    const MainAgentUiStep(
      pattern: 'the user writes {string} to Agon',
      handler: writeToAgon,
    ),
    const MainAgentUiStep(
      pattern: 'Agon answers with the model {string} and the effort {string}',
      handler: checkAnswerChoice,
    ),
    const MainAgentUiStep(
      pattern: "the user chose {string} with {string} in Agon's message box",
      handler: chooseAgentAndEffort,
    ),
    const MainAgentUiStep(
      pattern: 'the user closes the app and opens it again',
      handler: reopenTheApp,
    ),
    const MainAgentUiStep(
      pattern: "Agon's message box shows {string} with {string}",
      handler: checkBoxShows,
    ),
    const MainAgentUiStep(
      pattern: 'the runners {string} and {string} are paired',
      handler: pairTwoRunners,
    ),
    const MainAgentUiStep(
      pattern:
          'the runner {string} is online and the runner {string} is offline',
      handler: pairOfflineRunner,
    ),
    const MainAgentUiStep(
      pattern:
          'the runner {string} is online and the runner {string} is paused',
      handler: pairPausedRunner,
    ),
    const MainAgentUiStep(
      pattern: "the user opens the runner choice of Agon's message box",
      handler: openRunnerChoice,
    ),
    const MainAgentUiStep(
      pattern: 'it offers {string}, {string} and {string}',
      handler: checkOfferedRunners,
    ),
    const MainAgentUiStep(
      pattern: "the user chose the runner {string} in Agon's message box",
      handler: chooseRunner,
    ),
    const MainAgentUiStep(
      pattern: 'the user starts a new chat with Agon',
      handler: startChatOnRunner,
    ),
    const MainAgentUiStep(
      pattern: 'the chat runs on {string}',
      handler: checkChatRunsOn,
    ),
    const MainAgentUiStep(
      pattern: '{string} is logged in nowhere',
      handler: logOutEverywhere,
    ),
    const MainAgentUiStep(
      pattern: 'the user opens the agent choice of a message box',
      handler: openAgentChoice,
    ),
    const MainAgentUiStep(
      pattern: 'the agent choice does not offer {string}',
      handler: checkNotOffered,
    ),
    const MainAgentUiStep(
      pattern: 'the user cannot choose {string}',
      handler: checkCannotBeChosen,
    ),
  ];
}
