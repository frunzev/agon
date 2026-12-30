import 'package:agent_orchestration/shared/theme/layout_size.dart';
import 'package:agent_orchestration/shared/theme/page_metrics.dart';
import 'package:agent_orchestration/shared/widgets/gaps.dart';
import 'package:flutter/widgets.dart';

class AppPage extends StatelessWidget {
  const AppPage({required this.children, super.key});

  final List<Widget> children;

  @override
  Widget build(BuildContext context) {
    final LayoutSize layoutSize = LayoutSize.of(context);

    return SingleChildScrollView(
      padding: pagePaddingFor(layoutSize),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: spaceVertically(children, pageGap),
      ),
    );
  }
}
