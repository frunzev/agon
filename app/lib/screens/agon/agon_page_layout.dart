import 'package:flutter/widgets.dart';

class AgonPageLayout extends StatelessWidget {
  const AgonPageLayout({
    required this.page,
    required this.writingBar,
    required this.chat,
    super.key,
  });

  final Widget page;
  final Widget writingBar;
  final Widget? chat;

  @override
  Widget build(BuildContext context) {
    return LayoutBuilder(builder: _buildWithin);
  }

  Widget _buildWithin(BuildContext context, BoxConstraints limits) {
    final Widget? shownChat = chat;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        Expanded(child: page),
        ConstrainedBox(
          constraints: BoxConstraints(maxHeight: limits.maxHeight),
          child: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: <Widget>[
              writingBar,
              if (shownChat != null) Flexible(child: shownChat),
            ],
          ),
        ),
      ],
    );
  }
}
