import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/change_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/node/node_command_channel.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/library.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';

import '../../../../support/random_inputs.dart';
import '../../fakes/support/rule_inputs.dart';
import '../../fakes/support/simulated_scoped_rules.dart';
import '../../fakes/support/workspace_scope_inputs.dart';
import 'announced_rule_repositories.dart';
import 'identifier_ordered_records.dart';
import 'other_workspace_picks.dart';
import 'out_of_order_replies.dart';
import 'reply_race_properties.dart';
import 'simulated_catalog_node.dart';
import 'simulated_node_replies.dart';
import 'simulated_workspace_nodes.dart';

const List<String> _workspaceNames = <String>['home', 'lab', 'studio'];
const int _largestSeededRuleCount = 6;
const String _ruleKind = 'rule';
const node.AreaChanged _rulesChanged = node.AreaChanged(
  area: node.ChangeArea.rules,
);

final class OrderedRuleReplyRace implements ReplyRace {
  OrderedRuleReplyRace._({
    required this.node,
    required this.transport,
    required this.announcements,
    required this.workspaces,
    required this.rules,
    required this.workspaceIds,
    required NodeCommandChannel reloadChannel,
  }) : _reloadChannel = reloadChannel;

  final SimulatedCatalogNode node;
  @override
  final OutOfOrderReplyTransport transport;
  final AnnouncingNodeAnswer announcements;
  final NodeBackedWorkspaceRepository workspaces;
  final NodeBackedRuleRepository rules;
  final List<WorkspaceId> workspaceIds;
  final NodeCommandChannel _reloadChannel;
  @override
  final PendingRaceWork pendingWork = PendingRaceWork();

  void announceRuleChange() {
    pendingWork.start(rules.applyChange(_rulesChanged));
  }

  @override
  void deliverWaitingAnnouncement() {
    if (announcements.waitingAnnouncements == 0) {
      return;
    }
    announcements.takeAnnouncement();
    announceRuleChange();
  }

  Future<void> _releaseEverything() {
    return releaseRepliesAndAnnouncements(
      transport: transport,
      announcements: announcements,
      deliverAnnouncement: announceRuleChange,
    );
  }

  @override
  Future<void> settle() async {
    await _releaseEverything();
    await pendingWork.finish();
    await _releaseEverything();
  }

  @override
  List<String> describeShown() => _describeRules(rules.listRules());

  @override
  List<String> listShownIdentifiers() {
    return <String>[for (final Rule rule in rules.listRules()) rule.id.value];
  }

  @override
  Future<List<String>> describeReload() async {
    final NodeBackedRuleRepository reloaded = NodeBackedRuleRepository(
      channel: _reloadChannel,
      workspaceRepository: workspaces,
    );
    await reloaded.load();
    final List<String> described = _describeRules(reloaded.listRules());
    reloaded.dispose();
    return described;
  }

  @override
  void close() {
    rules.dispose();
    workspaces.dispose();
  }
}

List<String> _describeRules(List<Rule> rules) {
  return <String>[
    for (final Rule rule in rules)
      '${rule.id.value} ${describeRuleContent(rule)}',
  ];
}

Future<OrderedRuleReplyRace> openOrderedRuleReplyRace(Random random) async {
  final SimulatedWorkspaceNode seeded = buildSimulatedWorkspaceNode(
    _workspaceNames,
  );
  seedSimulatedRules(
    random: random,
    simulated: seeded.node,
    workspaceIds: seeded.workspaceIds,
    count: random.nextInt(_largestSeededRuleCount),
  );
  giveRandomIdentifiers(random, seeded.node.rules, kind: _ruleKind);
  final IdentifierOrderedCatalogNode ordered = IdentifierOrderedCatalogNode(
    seeded.node,
  );
  final AnnouncedRuleRepositories held = await openHeldRuleRepositories(
    answer: ordered.answer,
    random: random,
  );
  return OrderedRuleReplyRace._(
    node: seeded.node,
    transport: held.transport,
    announcements: held.announcements,
    workspaces: held.workspaces,
    rules: held.rules,
    workspaceIds: seeded.workspaceIds,
    reloadChannel: buildSimulatedChannel(ordered.answer),
  );
}

RuleDraft _randomRuleDraft(Random random, OrderedRuleReplyRace race) {
  return RuleDraft(
    title: 'Rule ${random.nextInt(1000)}',
    details: randomText(random),
    scope: randomScopeOver(random, race.workspaceIds),
  );
}

void createOrderedRaceRule(Random random, OrderedRuleReplyRace race) {
  final RuleDraft draft = _randomRuleDraft(random, race);
  race.pendingWork.start(race.rules.createRule(draft));
}

void updateOrderedRaceRule(Random random, OrderedRuleReplyRace race) {
  final List<Rule> listed = race.rules.listRules();
  if (listed.isEmpty) {
    return;
  }
  final RuleId ruleId = pickOne(random, listed).id;
  final RuleDraft draft = _randomRuleDraft(random, race);
  race.pendingWork.start(race.rules.updateRule(ruleId, draft));
}

void switchOrderedRuleWorkspace(Random random, OrderedRuleReplyRace race) {
  final WorkspaceId otherWorkspaceId = pickAnotherWorkspaceId(
    random,
    race.workspaces,
  );
  race.pendingWork.start(race.workspaces.switchWorkspace(otherWorkspaceId));
}

void addRuleElsewhere(Random random, OrderedRuleReplyRace race) {
  seedSimulatedRule(
    random: random,
    simulated: race.node,
    workspaceIds: race.workspaceIds,
    index: random.nextInt(1000),
  );
  race.node.rules.last['id'] = randomRecordIdentifier(random, _ruleKind);
  race.announceRuleChange();
}

void deleteRuleElsewhereInOrder(Random random, OrderedRuleReplyRace race) {
  if (race.node.rules.isEmpty) {
    return;
  }
  race.node.rules.remove(pickOne(random, race.node.rules));
  race.announceRuleChange();
}
