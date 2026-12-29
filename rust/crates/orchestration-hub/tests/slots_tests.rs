use orchestration_hub::slots::{SlotCounter, SlotError};
use proptest::prelude::*;

#[derive(Clone, Copy, Debug)]
enum SlotChange {
    Take,
    Release,
}

fn any_slot_change() -> impl Strategy<Value = SlotChange> {
    prop_oneof![Just(SlotChange::Take), Just(SlotChange::Release)]
}

fn any_capacity() -> impl Strategy<Value = u32> {
    prop_oneof![0_u32..8, Just(u32::MAX)]
}

proptest! {
    #[test]
    fn test_new_property_starts_with_every_slot_free(
        capacity in any_capacity(),
    ) {
        let counter = SlotCounter::new(capacity);

        prop_assert_eq!(counter.capacity(), capacity);
        prop_assert_eq!(counter.busy_slots(), 0);
    }

    #[test]
    fn test_take_slot_property_counts_work_beyond_the_capacity(
        capacity in 0_u32..6,
        changes in proptest::collection::vec(any_slot_change(), 0..40),
    ) {
        let mut counter = SlotCounter::new(capacity);
        let mut taken = 0_u32;
        for change in changes {
            match change {
                SlotChange::Take => {
                    counter = counter.take_slot();
                    taken += 1;
                }
                SlotChange::Release if taken == 0 => {
                    let released = counter.release_slot();
                    prop_assert_eq!(released, Err(SlotError::NoBusySlot));
                }
                SlotChange::Release => {
                    counter = counter
                        .release_slot()
                        .map_err(|problem| {
                            TestCaseError::fail(problem.to_string())
                        })?;
                    taken -= 1;
                }
            }

            prop_assert_eq!(counter.busy_slots(), taken.min(capacity));
            prop_assert_eq!(counter.capacity(), capacity);
        }
    }

    #[test]
    fn test_release_slot_property_undoes_take_slot(
        capacity in 1_u32..64,
        busy in 0_u32..64,
    ) {
        let mut counter = SlotCounter::new(capacity);
        for _ in 0..busy {
            counter = counter.take_slot();
        }

        let round_trip = counter.take_slot().release_slot();

        prop_assert_eq!(round_trip, Ok(counter));
    }
}
