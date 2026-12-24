import 'package:agent_orchestration/bridge/codecs/agent_catalog_values.dart';
import 'package:agent_orchestration/bridge/commands/agent_catalog_commands.dart';
import 'package:agent_orchestration/bridge/node/runner_settings.dart';
import 'package:agent_orchestration/data/gallery/gallery_agent_catalog.dart';
import 'package:flutter_test/flutter_test.dart';

import '../data/node_backed/support/host_account_harness.dart'
    show findHostLibrarySkipReason;
import 'support/agent_catalog_encoding.dart';
import 'support/host_node_rig.dart';

void main() {
  final HostNodeRig node = HostNodeRig(folderPrefix: 'agent_catalog_');

  setUp(node.createWorkingDirectory);

  tearDown(node.deleteWorkingDirectory);

  test('test_agent_catalog_property_the_gallery_shows_the_real_one', () async {
    await node.startWithRunner(const NoRunner());

    final AgentCatalog catalog = await node.channel.execute(
      const AgentCatalogCommand(),
    );

    expect(
      encodeAgentCatalog(galleryAgentCatalog),
      encodeAgentCatalog(catalog),
    );
  }, skip: findHostLibrarySkipReason());
}
