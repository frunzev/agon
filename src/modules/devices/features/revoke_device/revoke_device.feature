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

  Rule: A device revokes no device that opens more workspaces than itself

    @server
    Scenario: A device of one workspace cannot revoke a device of two
      Given "laptop" and "tablet" can read the task "Old plan"
      And "laptop" also uses the workspace "personal"
      When the user revokes "laptop" on "tablet"
      Then the revocation is refused with "not in every workspace"
      And "laptop" is still let in

    @server
    Scenario: A device of one workspace takes the other out of that one
      Given "laptop" and "tablet" can read the task "Old plan"
      And "laptop" also uses the workspace "personal"
      When the user takes "laptop" out of the shared workspace on "tablet"
      And the user writes the task "New plan"
      Then with all it kept "laptop" can read "Old plan" but not "New plan"

    @server
    Scenario: No workspace of its own protects a device from the one that let it in
      Given "laptop" and "tablet" can read the task "Old plan"
      And "tablet" creates the workspace "hobby" for itself alone
      When the user revokes "tablet"
      And the user writes the task "New plan"
      Then with all it kept "tablet" can read "Old plan" but not "New plan"

  Rule: Devices that a revoked device let in can go with it

    @ui
    Scenario: The user sees what a device let in
      Given "gpu-box" let in "borrowed-pc"
      When the user opens the section "Devices"
      And the user presses "Revoke" for "gpu-box"
      Then the page says "borrowed-pc" beside "It also let in"

    @ui
    Scenario: The user revokes a device and all it let in
      Given "gpu-box" let in "borrowed-pc"
      When the user opens the section "Devices"
      And the user presses "Revoke" for "gpu-box"
      And the user presses "Revoke it and all it let in"
      Then "gpu-box" is no longer paired
      And "borrowed-pc" is no longer paired

    @ui
    Scenario: The user is told before nobody can open a workspace any more
      Given "gpu-box" let in "borrowed-pc"
      And only "gpu-box" and "borrowed-pc" open one of the workspaces
      When the user opens the section "Devices"
      And the user presses "Revoke" for "gpu-box"
      Then the page warns "If you also revoke all it let in, nobody can open 1 of their workspaces any more"
      And the page does not warn "After this, nobody can open"

    @ui
    Scenario: The user revokes only the device
      Given "gpu-box" let in "borrowed-pc"
      When the user opens the section "Devices"
      And the user presses "Revoke" for "gpu-box"
      And the user presses "Revoke device"
      Then "gpu-box" is no longer paired
      And "borrowed-pc" is still paired

  Rule: Work of a revoked device stops

    @server
    Scenario: A job of a revoked device starts no more runs
      Given "tablet" created the job "Nightly check" repeating every day at 02:00
      When the user revokes "tablet"
      And the time reaches 02:00 tomorrow
      Then no run of "Nightly check" starts

    @server
    Scenario: A job goes on after the user confirmed it
      Given "tablet" created the job "Nightly check" repeating every day at 02:00
      And the user revokes "tablet"
      When the user confirms the job "Nightly check"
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
    Scenario: A task that was locked with the old key is refused
      Given "laptop" and "tablet" can read the task "Old plan"
      And "laptop" locked the task "Half plan" but has not sent it yet
      When the user revokes "tablet"
      And the locked task reaches the app server
      Then the app server refuses it because the key has changed
      And with all it kept "tablet" can read "Old plan" but not "Half plan"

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
