Feature: Revoke device

  Rule: A device is revoked only after the user confirms it

    @ui
    Scenario: The user confirms
      Given "gpu-box" is still paired
      When the user opens the section "Devices"
      And the user presses "Revoke" for "gpu-box"
      And the user presses "Revoke device"
      Then "gpu-box" is no longer paired

    @ui
    Scenario: The user keeps the device
      Given "gpu-box" is still paired
      When the user opens the section "Devices"
      And the user presses "Revoke" for "gpu-box"
      And the user presses "Keep device"
      Then "gpu-box" is still paired

  Rule: Work of a revoked device stops

    @server
    Scenario: A job of a revoked device starts no more runs
      Given "tablet" created the job "Nightly check" repeating every day at 02:00
      When the user revokes "tablet"
      And the time reaches 02:00 tomorrow
      Then no run of "Nightly check" starts

    @server
    Scenario: A job goes on after the user saved it again
      Given "tablet" created the job "Nightly check" repeating every day at 02:00
      And the user revokes "tablet"
      When the user saves the job "Nightly check" again
      And the time reaches 02:00 tomorrow
      Then a run of "Nightly check" starts

    @server
    Scenario: The running work of a revoked device is cancelled
      Given "tablet" started the job "Nightly check" by hand
      When the user revokes "tablet"
      Then the run of "Nightly check" is cancelled

  Rule: A device that goes reads nothing that is written afterwards

    @server
    Scenario: A revoked device cannot read what is written after
      Given "laptop" and "tablet" can read the task "Old plan"
      When the user revokes "tablet"
      And the user writes the task "New plan"
      Then with all it kept "tablet" can read "Old plan" but not "New plan"

    @server
    Scenario: The devices that stay read old and new work
      Given "laptop" and "tablet" can read the task "Old plan"
      When the user revokes "tablet"
      And the user writes the task "New plan"
      Then "laptop" can read "Old plan" and "New plan"

    @server
    Scenario: A device that was off gets the new key when it is back
      Given "laptop" and "tablet" can read the task "Old plan"
      And "laptop" is switched off
      When the user revokes "tablet"
      And the user writes the task "New plan"
      And "laptop" is switched on again
      Then "laptop" can read "Old plan" and "New plan"
