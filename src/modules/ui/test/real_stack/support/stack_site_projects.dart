import 'package:agent_orchestration/shared/bridge/codecs/workspace_values.dart'
    as node;
import 'package:flutter_test/flutter_test.dart';

import 'real_stack.dart';
import 'stack_catalog.dart';

const String siteProjectName = 'site';
const String _siteRepositoryAddress = 'github.com/example/site';

typedef StackWithProject = ({RealStack stack, node.Project project});

Future<StackWithProject> openStackWithSiteProject(WidgetTester tester) async {
  final RealStack stack = await RealStack.openWithAccount(tester);
  final node.Project project = await createProjectOnNode(
    tester,
    stack: stack,
    projectName: siteProjectName,
    repositoryAddress: _siteRepositoryAddress,
  );
  return (stack: stack, project: project);
}
