import 'package:agent_orchestration/shared/data/models/agent_kind.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';

import 'gallery_identifiers.dart';

const List<String> _allowedHosts = <String>['api.anthropic.com', 'github.com'];

RunnerAgent _reportSandboxAgent(AgentKind agent, AgentLoginState state) {
  return RunnerAgent(agent: agent, place: AgentPlace.container, state: state);
}

final List<RunnerAgent> _claudeCodeOnly = <RunnerAgent>[
  _reportSandboxAgent(AgentKind.claudeCode, AgentLoginState.loggedIn),
  _reportSandboxAgent(AgentKind.codex, AgentLoginState.notLoggedIn),
  _reportSandboxAgent(AgentKind.geminiCli, AgentLoginState.notLoggedIn),
];

final List<RunnerAgent> _claudeCodeAndCodex = <RunnerAgent>[
  _reportSandboxAgent(AgentKind.claudeCode, AgentLoginState.loggedIn),
  _reportSandboxAgent(AgentKind.codex, AgentLoginState.loggedIn),
  _reportSandboxAgent(AgentKind.geminiCli, AgentLoginState.notLoggedIn),
];

final List<Runner> galleryRunners = List<Runner>.unmodifiable(<Runner>[
  Runner(
    deviceId: GalleryDeviceIds.macStudio,
    labels: const <String>['mac', 'arm64', 'xcode'],
    slotsTotal: 4,
    slotsBusy: 1,
    link: RunnerLink.localNetwork,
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
    link: RunnerLink.localNetwork,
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
    link: RunnerLink.localNetwork,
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
