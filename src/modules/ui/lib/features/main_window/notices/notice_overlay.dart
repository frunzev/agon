import 'package:agent_orchestration/features/main_window/notices/app_notice.dart';
import 'package:agent_orchestration/features/main_window/notices/app_notice_card.dart';
import 'package:agent_orchestration/features/main_window/notices/closed_notices.dart';
import 'package:agent_orchestration/features/main_window/notices/notice_tracker.dart';
import 'package:agent_orchestration/features/main_window/notices/self_closing_notice.dart';
import 'package:agent_orchestration/shared/background/system_notifications.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/layout_size.dart';
import 'package:flutter/widgets.dart';

const double _stackWidth = 384;

class NoticeOverlay extends StatefulWidget {
  const NoticeOverlay({
    required this.dependencies,
    required this.navigation,
    required this.child,
    super.key,
  });

  final AppDependencies dependencies;
  final AppNavigation navigation;
  final Widget child;

  @override
  State<NoticeOverlay> createState() => _NoticeOverlayState();
}

class _NoticeOverlayState extends State<NoticeOverlay> {
  late final NoticeTracker _tracker = NoticeTracker(widget.dependencies);
  late final ClosedNotices _closedNotices = ClosedNotices(widget.dependencies);
  late final Listenable _shownState = Listenable.merge(<Listenable?>[
    _tracker,
    widget.navigation,
    widget.dependencies.systemNotifications?.isAppInForeground,
  ]);

  @override
  void initState() {
    super.initState();
    _shownState.addListener(_refresh);
  }

  @override
  void dispose() {
    _shownState.removeListener(_refresh);
    _tracker.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final bool isCompact = LayoutSize.of(context).isCompact;
    final double margin = isCompact ? AppSpacing.space4 : AppSpacing.space5;

    return Stack(
      children: <Widget>[
        Positioned.fill(child: widget.child),
        Positioned(
          top: margin,
          right: margin,
          left: isCompact ? margin : null,
          width: isCompact ? null : _stackWidth,
          child: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.stretch,
            spacing: AppSpacing.space2,
            children: <Widget>[
              for (final AppNotice notice in _tracker.notices)
                if (_isShown(notice)) _buildNotice(notice),
            ],
          ),
        ),
      ],
    );
  }

  bool _isShown(AppNotice notice) {
    final AppRoute currentRoute = widget.navigation.currentRoute;
    return !_closedNotices.contains(notice) && !notice.isShownOn(currentRoute);
  }

  Widget _buildNotice(AppNotice notice) {
    final SystemNotifications? systemNotifications =
        widget.dependencies.systemNotifications;
    final bool isAppInForeground =
        systemNotifications == null ||
        systemNotifications.isAppInForeground.value;
    final Widget card = AppNoticeCard(
      notice: notice,
      onOpened: () => widget.navigation.openRoute(notice.page),
      onClosed: () => _close(notice),
    );
    if (!isAppInForeground) {
      return card;
    }

    return SelfClosingNotice(
      key: ValueKey<String>(notice.cause),
      onClosed: () => _close(notice),
      child: card,
    );
  }

  void _close(AppNotice notice) {
    _closedNotices.add(notice);
    _refresh();
  }

  void _refresh() {
    setState(() => _closedNotices.forgetEndedCauses(_tracker.notices));
  }
}
