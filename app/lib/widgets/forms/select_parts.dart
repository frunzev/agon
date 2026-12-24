enum SelectParts {
  whole,
  withoutChevron,
  leadingAndChevron,
  leadingOnly;

  bool get showsValue {
    return this == SelectParts.whole || this == SelectParts.withoutChevron;
  }

  bool get showsChevron {
    return this == SelectParts.whole || this == SelectParts.leadingAndChevron;
  }
}
