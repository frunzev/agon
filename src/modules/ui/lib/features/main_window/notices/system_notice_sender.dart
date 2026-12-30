import 'dart:async';

import 'package:agent_orchestration/features/main_window/notices/app_notice.dart';
import 'package:agent_orchestration/features/main_window/notices/notice_tracker.dart';
import 'package:agent_orchestration/shared/background/system_notifications.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';

final class SystemNoticeSender {
  SystemNoticeSender({
    required this.notifications,
    required this.tracker,
    required this.navigation,
  });

  final SystemNotifications notifications;
  final NoticeTracker tracker;
  final AppNavigation navigation;
  Map<String, AppNotice> _noticesByCause = const <String, AppNotice>{};

  void start() {
    tracker.addListener(_followNotices);
    notifications.openedIdentifiers.listen(_openNotice);
    _followNotices();
  }

  void _followNotices() {
    final Map<String, AppNotice> previousNotices = _noticesByCause;
    _noticesByCause = <String, AppNotice>{
      for (final AppNotice notice in tracker.notices) notice.cause: notice,
    };

    for (final String cause in previousNotices.keys) {
      if (!_noticesByCause.containsKey(cause)) {
        unawaited(notifications.withdraw(cause));
      }
    }

    if (notifications.isAppInForeground.value) {
      return;
    }
    for (final AppNotice notice in _noticesByCause.values) {
      if (!previousNotices.containsKey(notice.cause)) {
        unawaited(
          notifications.show(
            identifier: notice.cause,
            text: notice.announcement,
          ),
        );
      }
    }
  }

  void _openNotice(String cause) {
    final AppNotice? notice = _noticesByCause[cause];
    if (notice != null) {
      navigation.openRoute(notice.page);
    }
  }
}
