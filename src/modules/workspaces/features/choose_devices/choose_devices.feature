Feature: Choose devices

  Rule: A machine that keeps a backup stays in its workspaces

    @server
    Scenario: A backup machine is not taken out of its workspace
      Given "desktop" keeps a backup of the app server on "laptop"
      When the user takes "desktop" out of its workspace
      Then the app says "stop the backup first"
      And "desktop" is still in its workspace

    @server
    Scenario: A machine taken off backups can leave its workspace
      Given "desktop" keeps a backup of the app server on "laptop"
      When the user turns off backups for "desktop"
      And the user takes "desktop" out of its workspace
      Then "desktop" is no longer in its workspace

  Rule: Only a member lets a device into a workspace

    @runner
    Scenario: A workspace the app server made up is refused
      Given the app server offers "laptop" a workspace with its own key
      When "laptop" reads its account again
      Then "laptop" does not take the workspace

    @runner
    Scenario: A device the app server put into a workspace is refused
      Given no member let the client "guest" into the workspace "work"
      When the app server lists "guest" in the workspace "work"
      And "guest" asks a runner of "work" for a terminal
      Then the runner refuses "guest"

  Rule: A workspace keeps a client that can open it, unless that client is revoked

    @server
    Scenario: The only client cannot leave its workspace
      Given "laptop" is the only client of its workspace
      And "home-pc" is a client of another workspace
      When the user takes "laptop" out of its workspace
      Then the change is refused with "add another client first"
      And "laptop" is still in its workspace

  Rule: A user chooses which devices a workspace uses

    @ui
    Scenario: A removed device stays paired
      Given the open workspace uses "gpu-box"
      When the user opens the section "Devices"
      And the user presses "Remove" for "gpu-box"
      Then the open workspace no longer uses "gpu-box"
      And "gpu-box" is still paired

    @ui
    Scenario: A paired device is added
      Given the open workspace does not use "gpu-box"
      When the user opens the section "Devices"
      And the user presses "Add a device"
      And the user presses "Add" for "gpu-box"
      Then the open workspace uses "gpu-box"

    @server
    Scenario: Any client of every workspace puts a device back
      Given "laptop" is paired as "Client"
      And "office-pc" is paired as "Runner"
      When the user takes "office-pc" out of its workspace
      And the user adds "office-pc" again on "laptop"
      Then "office-pc" takes runs

    @ui
    Scenario: A computer in no workspace says what to do
      Given the client "laptop" is in no workspace
      When the user opens Devices on "laptop"
      Then the page shows "This device is in no workspace"
      And the page shows how to add "laptop" from another device

  Rule: A device that goes reads nothing that is written afterwards

    @server
    Scenario: Taking a device out of one workspace changes only its key
      Given "laptop" and "tablet" can read the task "Old plan"
      And "tablet" also uses the workspace "personal"
      When the user takes "tablet" out of the workspace "personal"
      Then only the workspace "personal" has a new key

    @server
    Scenario: A device that leaves by itself leads to a new key
      Given "laptop" and "tablet" can read the task "Old plan"
      When "tablet" leaves its workspace by itself
      And the workspace has a new key a moment later
      And the user writes the task "New plan"
      Then with all it kept "tablet" can read "Old plan" but not "New plan"

    @server
    Scenario: A revoked device cannot stop the next change of the key
      Given "laptop" and "tablet" can read the task "Old plan"
      And "tablet" hands every device a made-up key that was changed 30 times
      When the user revokes "tablet"
      And the workspace has a new key a moment later
      And the user writes the task "New plan"
      Then "laptop" can read "Old plan" and "New plan"
      And with all it kept "tablet" can read "Old plan" but not "New plan"

    @server
    Scenario: One device cannot keep changing the key of a workspace
      Given "laptop" and "tablet" can read the task "Old plan"
      When "tablet" changes the key of the workspace 32 times on one day
      Then the app server refuses the next change of the key by "tablet"
      And "laptop" can change the key of the workspace
