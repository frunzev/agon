import 'package:flutter/material.dart';

final class AppColors extends ThemeExtension<AppColors> {
  const AppColors({
    required this.ground,
    required this.paper,
    required this.raised,
    required this.sunken,
    required this.pointedFill,
    required this.ink,
    required this.inkMuted,
    required this.line,
    required this.lineStrong,
    required this.fieldLine,
    required this.fieldFill,
    required this.filterFill,
    required this.softFill,
    required this.softFillHovered,
    required this.action,
    required this.actionTint,
    required this.actionFill,
    required this.attention,
    required this.attentionTint,
    required this.danger,
    required this.dangerTint,
    required this.dangerFill,
    required this.onFill,
    required this.added,
    required this.addedTint,
    required this.codeKeyword,
    required this.codeString,
    required this.codeFunction,
    required this.codeNumber,
    required this.shadow,
  });

  static const Color transparent = Color(0x00000000);
  static const Color scrim = Color(0x99030303);
  static const Color qrInk = Color(0xFF121212);
  static const Color qrPaper = Color(0xFFFFFFFF);

  final Color ground;
  final Color paper;
  final Color raised;
  final Color sunken;
  final Color pointedFill;
  final Color ink;
  final Color inkMuted;
  final Color line;
  final Color lineStrong;
  final Color fieldLine;
  final Color fieldFill;
  final Color filterFill;
  final Color softFill;
  final Color softFillHovered;
  final Color action;
  final Color actionTint;
  final Color actionFill;
  final Color attention;
  final Color attentionTint;
  final Color danger;
  final Color dangerTint;
  final Color dangerFill;
  final Color onFill;
  final Color added;
  final Color addedTint;
  final Color codeKeyword;
  final Color codeString;
  final Color codeFunction;
  final Color codeNumber;
  final Color shadow;

  @override
  AppColors copyWith() => this;

  @override
  AppColors lerp(AppColors? other, double t) {
    if (other == null || t < 0.5) {
      return this;
    }
    return other;
  }
}
