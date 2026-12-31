import 'package:agent_orchestration/shared/data/models/runner.dart';

const String agentPlaceTitle = 'Where agents run';
const String sandboxTitle = 'Sandbox';
const String sandboxQuestionLabel = 'What the sandbox does';
const String sandboxOnText =
    'Agents work only in containers. They see nothing of this computer.';
const String sandboxOffText =
    'Off. Agents can see and use everything on this computer.';
const String sandboxMeaningText =
    'With the sandbox on, every agent works in its own container in Docker. '
    'It gets the project of its task and its own login, and nothing else of '
    'this computer.';
const String sandboxDangerTitle =
    'Without the sandbox this is very, very dangerous';
const String sandboxDangerText =
    'Agents can then read, change and send everything on this computer: '
    'files, passwords, photos, logins. One bad web page or file can trick an '
    'agent into doing it.';
const String sandboxOffTitle = 'The sandbox is off';
const String turnSandboxOffTitle = 'Turn the sandbox off?';
const String turnSandboxOffLabel = 'Turn it off anyway';
const String keepSandboxOnLabel = 'Keep the sandbox on';
const String closeSandboxHelpLabel = 'Close';
const String setUpSandboxLabel = 'Set up the sandbox';
const String loginStaysInSandboxText =
    'The login stays in the sandbox. This computer keeps nothing of it.';
const String containerNetworkTitle = 'Network in Docker';
const String runnerProblemTitle = "This computer can't run tasks";

String describeTaskPlaceTitle(AgentPlace place) {
  return switch (place) {
    AgentPlace.container => 'In Docker',
    AgentPlace.localProcess => 'On the computer',
  };
}

String describeTaskPlaceDetail(AgentPlace place) {
  return switch (place) {
    AgentPlace.container => 'New container for each run',
    AgentPlace.localProcess => 'Very dangerous: agents see this computer',
  };
}

String describeRunnerOffers(List<AgentPlace> offers) {
  final bool offersContainer = offers.contains(AgentPlace.container);
  final bool offersLocal = offers.contains(AgentPlace.localProcess);
  if (offersContainer && offersLocal) {
    return 'In Docker or on its own computer';
  }
  if (offersContainer) {
    return 'In Docker';
  }
  if (offersLocal) {
    return 'On its own computer';
  }
  return 'Nowhere right now';
}

String describeMissingPlaceTitle(AgentPlace place) {
  switch (place) {
    case AgentPlace.container:
      return 'No runner offers Docker right now';
    case AgentPlace.localProcess:
      return 'No runner runs agents on its own computer right now';
  }
}

String describeMissingPlaceDetail(AgentPlace place) {
  switch (place) {
    case AgentPlace.container:
      return "This task's agents run in Docker. It starts by itself once an "
          'online runner offers it.';
    case AgentPlace.localProcess:
      return "This task's agents run on the runner's computer. It starts by "
          'itself once an online runner offers it.';
  }
}
