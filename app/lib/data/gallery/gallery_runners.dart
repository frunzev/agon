import 'package:agent_orchestration/data/gallery/gallery_identifiers.dart';
import 'package:agent_orchestration/data/models/agent_kind.dart';
import 'package:agent_orchestration/data/models/runner.dart';

const List<String> _allowedHosts = <String>['api.anthropic.com', 'github.com'];

RunnerAgent _reportDockerAgent(AgentKind agent, AgentLoginState state) {
  return RunnerAgent(agent: agent, place: AgentPlace.container, state: state);
}

final List<RunnerAgent> _claudeCodeOnly = <RunnerAgent>[
  _reportDockerAgent(AgentKind.claudeCode, AgentLoginState.loggedIn),
  _reportDockerAgent(AgentKind.codex, AgentLoginState.notLoggedIn),
  _reportDockerAgent(AgentKind.geminiCli, AgentLoginState.notLoggedIn),
];

final List<RunnerAgent> _claudeCodeAndCodex = <RunnerAgent>[
  _reportDockerAgent(AgentKind.claudeCode, AgentLoginState.loggedIn),
  _reportDockerAgent(AgentKind.codex, AgentLoginState.loggedIn),
  _reportDockerAgent(AgentKind.geminiCli, AgentLoginState.notLoggedIn),
];

final List<Runner> galleryRunners = List<Runner>.unmodifiable(<Runner>[
  Runner(
    deviceId: GalleryDeviceIds.macStudio,
    labels: const <String>['mac', 'arm64', 'xcode'],
    slotsTotal: 4,
    slotsBusy: 1,
    link: RunnerLink.direct,
    online: true,
    acceptingNewRuns: true,
    offers: const <AgentPlace>[AgentPlace.container],
    allowedHosts: _allowedHosts,
    agents: _claudeCodeAndCodex,
  ),
  Runner(
    deviceId: GalleryDeviceIds.officeServer,
    labels: const <String>['linux', 'x64'],
    slotsTotal: 2,
    slotsBusy: 1,
    link: RunnerLink.direct,
    online: true,
    acceptingNewRuns: true,
    offers: const <AgentPlace>[AgentPlace.container],
    allowedHosts: _allowedHosts,
    agents: _claudeCodeAndCodex,
  ),
  Runner(
    deviceId: GalleryDeviceIds.gpuBox,
    labels: const <String>['gpu', 'cuda'],
    slotsTotal: 1,
    slotsBusy: 0,
    link: RunnerLink.relay,
    online: true,
    acceptingNewRuns: true,
    offers: const <AgentPlace>[AgentPlace.container],
    allowedHosts: _allowedHosts,
    agents: _claudeCodeOnly,
  ),
  Runner(
    deviceId: GalleryDeviceIds.oldMacbook,
    labels: const <String>['mac'],
    slotsTotal: 2,
    slotsBusy: 0,
    link: RunnerLink.unreachable,
    online: false,
    acceptingNewRuns: true,
    offers: const <AgentPlace>[AgentPlace.localProcess],
    allowedHosts: _allowedHosts,
  ),
]);
