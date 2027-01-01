Feature: Backups

  Rule: The main data can be kept on several machines as backup

    @server
    Scenario: Every saved change reaches each backup
      Given "laptop" hosts the app server
      And "desktop" and "mini" keep backups of it
      When the user saves the task "Fix login"
      Then the backups on "desktop" and "mini" hold "Fix login"

    @server
    Scenario: A backup takes over when the app server stops
      Given "laptop" hosts the app server holding the task "Fix login"
      And "desktop" keeps a backup of it
      When "laptop" stops answering
      Then "desktop" becomes the active app server
      And the app server on "desktop" holds "Fix login"

    @server
    Scenario: An agent hears the answer of the user after a takeover
      Given "laptop" hosts the app server
      And an agent on "office-pc" asks to push its work on "Fix login"
      And "desktop" became a backup since then
      When "laptop" stops answering
      And the user allows the push on "desktop"
      Then the agent pushes its work

    @server
    Scenario: A backup refuses changes while the app server runs
      Given "laptop" hosts the app server
      And "desktop" keeps a backup of it
      When a client sends a change to the backup on "desktop"
      Then the change is refused with "this app server is a backup"

    @server
    Scenario: A backup refuses a tampered copy
      Given "desktop" keeps a backup of the app server on "laptop"
      When "desktop" receives a copy whose audit log was altered
      Then "desktop" keeps its previous copy

    @server
    Scenario: A backup lets in no device that the app server made up
      Given "laptop" hosts the app server
      And "desktop" keeps a backup of it
      And "laptop" lists "ghost" although no device let it in
      When the user revokes the running "laptop" on "desktop"
      Then the app server on "desktop" gives "ghost" nothing

    @server
    Scenario: A revoked machine stops keeping a backup
      Given "desktop" keeps a backup of the app server on "laptop"
      When the user revokes "desktop"
      Then "desktop" receives no more copies
      And "desktop" never takes over

    @server
    Scenario: Only a client machine can keep a backup
      Given the runner "office-pc" is paired
      When "office-pc" asks to keep a backup
      Then the request is refused

    @ui
    Scenario: The app shows every backup and how far behind it is
      Given "desktop" and "mini" keep backups of the app server
      When the user opens the app server settings
      Then the settings list "desktop" and "mini" as backups
      And each backup shows how many changes it is behind

    @ui
    Scenario: The shown backup state keeps up by itself
      Given "desktop" keeps a backup that is 9 changes behind
      And the user opened the app server settings
      When the backup on "desktop" catches up
      Then "desktop" soon shows "Backup · Up to date"

  Rule: A backup never replaces newer data without asking

    @server
    Scenario: A backup that has not reached the app server does not take over
      Given "desktop" keeps a backup of the app server on "laptop"
      And "desktop" has not reached "laptop" since it started
      When "laptop" does not answer
      Then "desktop" stays a backup

    @server
    Scenario: A backup that missed the newest change asks first
      Given "desktop" keeps a backup of the app server on "laptop"
      When "desktop" cannot save the newest change from "laptop"
      And "laptop" stops answering
      Then "desktop" asks before it uses its copy
      And "desktop" stays a backup

    @ui
    Scenario: The user decides whether an old backup takes over
      Given "desktop" has not reached the app server since it started
      When the user opens the app on "desktop"
      Then the app says how old the copy on "desktop" is
      And it asks before "desktop" becomes the app server

    @ui
    Scenario: Without a copy the user can only try again or pair again
      Given "desktop" keeps no copy of the app server, which is off
      When the user opens the app on "desktop"
      Then the app says that the app server does not answer
      And trying again and entering a pairing code are all it offers

    @ui
    Scenario: The app opens when the app server answers again
      Given "desktop" keeps no copy of the app server, which is off
      When the user opens the app on "desktop"
      And the user presses "Try again" once the app server is back
      Then the app opens on "desktop"

    @ui
    Scenario: The app opens by itself when the app server answers again
      Given "desktop" keeps no copy of the app server, which is off
      When the user opens the app on "desktop"
      And the app server answers again while the user waits
      Then the app opens on "desktop"

    @ui
    Scenario: The user keeps waiting for the app server
      Given "desktop" has not reached the app server since it started
      When the user opens the app on "desktop"
      And the user chooses "Use this copy" and then "Keep waiting"
      Then "desktop" does not become the app server
      And the app still offers "Try again" and "Use this copy"

    @server
    Scenario: An old copy is used only after the user says so
      Given "desktop" asks whether to use its old copy
      When the user chooses to use the copy on "desktop"
      Then "desktop" becomes the active app server
      And the app opens on "desktop" when it starts again

    @server
    Scenario: The question ends when the app server answers again
      Given "desktop" asks whether to use its old copy
      When "laptop" starts again
      Then "desktop" no longer asks
      And "desktop" stays a backup

    @server
    Scenario: A revoked app server does not take its place back
      Given the user revoked "laptop" and "desktop" is the app server
      When "laptop" starts again and claims to be the app server
      Then "desktop" stays the app server
      And no machine takes data from "laptop"

    @server
    Scenario: No device asks a revoked app server
      Given "laptop" hosts the app server
      And "mini" is paired with it
      And "desktop" keeps a backup of it
      And the user revoked "laptop" after "desktop" took over
      When "desktop" is off and "laptop" claims to be the app server
      Then "mini" does not ask "laptop"

    @server
    Scenario: A device that was off follows the new app server
      Given "laptop" hosts the app server
      And "mini" is paired with it
      And "desktop" keeps a backup of it
      And "mini" is off while the user revokes "laptop" after "desktop" took over
      When "laptop" and then "mini" are switched on again
      Then the new task "Fix login" from "mini" is saved on "desktop" and not on "laptop"

    @server
    Scenario: A device that was off believes the revocation and not the higher claim
      Given "laptop" hosts the app server
      And "mini" is paired with it
      And "desktop" keeps a backup of it
      And "mini" is off while the user revokes "laptop" after "desktop" took over
      And "desktop" is off and "laptop" claims to be the app server
      When "desktop" and then "mini" are switched on again
      Then the new task "Fix login" from "mini" is saved on "desktop" and not on "laptop"

    @server
    Scenario: A device that was off follows no device that the revoked app server let in
      Given "laptop" hosts the app server
      And "mini" is paired with it
      And "desktop" keeps a backup of it
      And "mini" is off while the user revokes "laptop" after "desktop" took over
      And "laptop" lets in "helper" and names it the app server
      When "laptop" and then "mini" are switched on again
      Then the new task "Fix login" from "mini" is saved on "desktop" and not on "laptop"

    @server
    Scenario: A device that the revoked app server let in secretly goes with it
      Given "laptop" hosts the app server
      And "mini" is paired with it
      And "desktop" keeps a backup of it
      And "mini" is off while the user revokes "laptop" after "desktop" took over
      And only "mini" knows since before that "laptop" let in "helper"
      And "laptop" lets in "helper" and names it the app server
      When "laptop" and then "mini" are switched on again
      Then the new task "Fix login" from "mini" is saved on "desktop" and not on "laptop"

    @server
    Scenario: A backup that was off copies the new app server and not the higher claim
      Given "laptop" hosts the app server
      And "desktop" keeps a backup of it
      And "mini" keeps a backup of it
      And "mini" is off while the user revokes "laptop" after "desktop" took over
      And "desktop" is off and "laptop" claims to be the app server
      When "desktop" and then "mini" are switched on again
      Then "mini" copies the data of "desktop" and not of "laptop"

    @server
    Scenario: A device remembers a backup that the app server left out
      Given "laptop" hosts the app server
      And "mini" is paired with it
      And "desktop" keeps a backup of it
      And "laptop" no longer names "desktop" to "mini"
      And "mini" is off while the user revokes "laptop" on "desktop"
      When "laptop" and then "mini" are switched on again
      Then the new task "Fix login" from "mini" is saved on "desktop" and not on "laptop"

    @server
    Scenario: A revoked app server notices it when it starts again
      Given the user revoked "laptop" and "desktop" is the app server
      When "laptop" starts again
      Then "laptop" does not become the app server

    @server
    Scenario: Files sent in chats are still there after a takeover
      Given the user sent the file "notes.txt" in the chat of "Fix login"
      When the backup on "desktop" takes over
      Then "notes.txt" still opens from the chat of "Fix login"

    @server
    Scenario: An app server with older data takes no work from a runner
      Given the runner "office-pc" is paired
      And "office-pc" holds work of "Fix login", unknown to its app server
      And "office-pc" holds work of the saved task "Add search"
      When the user deletes the task "Add search"
      Then the work of "Add search" goes from the runner
      And the work of "Fix login" stays on the runner

  Rule: Work saved on a former app server is not lost

    @server
    Scenario: Work saved while the new app server was off comes along
      Given "laptop" hosts the app server
      And "desktop" keeps a backup of it
      And "desktop" took over from "laptop" and is off since then
      When the user saves the task "Fix login" on "laptop" once it is on again
      And "desktop" starts again
      Then the app server on "desktop" holds "Fix login"
      And the app server on "laptop" holds "Fix login"
      And the log says that "laptop" brought its changes

    @server
    Scenario: A task changed on both app servers keeps the newer version
      Given "laptop" hosts the app server holding the task "Fix login"
      And "desktop" keeps a backup of it
      And "desktop" took over from "laptop", renamed "Fix login" to "Fix logout" and is off since then
      When the user renames "Fix login" to "Fix signup" on "laptop" once it is on again
      And "desktop" starts again
      Then the app server on "laptop" holds "Fix logout"
      And "laptop" keeps its own version in a file

  Rule: The machine that runs the app server can be revoked while it runs

    @server
    Scenario: A machine with a backup takes the place of the revoked app server
      Given "laptop" hosts the app server holding the task "Fix login"
      And "desktop" and "mini" keep backups of it
      When the user revokes the running "laptop" on "desktop"
      Then "desktop" becomes the active app server
      And the app server on "desktop" holds "Fix login"
      And "mini" keeps its backup of "desktop" without "laptop"

    @server
    Scenario: An app server that claims the last number can still be revoked
      Given "laptop" hosts the app server holding the task "Fix login"
      And "desktop" is paired with it
      And "laptop" claims the last possible number as the app server
      And "desktop" keeps a backup of it
      When the user revokes the running "laptop" on "desktop"
      Then "desktop" becomes the active app server
      And "desktop" leads without a break
      And the app server on "desktop" holds "Fix login"

    @server
    Scenario: A machine without a backup says where to revoke it
      Given "laptop" hosts the app server
      And "mini" is paired with it
      When the user tries to revoke the running "laptop" on "mini"
      Then the change is refused with "revoke it on a computer that keeps a backup"

  Rule: Nothing that a backup once held disappears from the log

    @server
    Scenario: A hacked app server cannot hide an event by taking over again
      Given "laptop" hosts the app server holding the task "Fix login"
      And "desktop" keeps a backup of it
      When "laptop" takes over again with a log without its first event
      Then the log on "desktop" still shows that event as left out

  Rule: A user chooses which machines keep backups

    @server
    Scenario: A machine chosen for backups starts keeping a copy
      Given "laptop" hosts the app server
      When the user turns on backups for "desktop"
      Then "desktop" keeps a backup of the app server

    @server
    Scenario: A machine taken off backups deletes its copy
      Given "desktop" keeps a backup of the app server
      When the user turns off backups for "desktop"
      Then "desktop" receives no more copies
      And "desktop" deletes its copy

    @server
    Scenario: A machine not chosen keeps no copy
      Given "laptop" hosts the app server
      And the user turned on backups only for "desktop"
      When the user saves the task "Fix login"
      Then "mini" holds no copy of the app server data

    @ui
    Scenario: The settings offer a backup switch for each able machine
      Given the clients "desktop" and "mini" and the runner "office-pc"
      When the user opens the app server settings
      Then "desktop" and "mini" each have a backup switch
      And "office-pc" has no backup switch

    @ui
    Scenario: Each machine is listed once with its backup state
      Given "laptop" hosts the app server
      And "desktop" keeps a backup of the app server
      When the user opens the app server settings on "desktop"
      Then "laptop" shows only "Active server"
      And "desktop" shows "This device · Backup · Up to date"
      And the switch of "desktop" turns its backup off

  Rule: The app server and its backups cannot read any name

    @server
    Scenario: No copy of the data holds a readable name
      Given "laptop" hosts the app server holding the task "Fix login"
      And "desktop" keeps a backup of it
      When the user adds the folder "cat-photos" to the project "acme-app"
      Then no copy on "laptop" or "desktop" can be searched for them
      And the user still sees all of them

    @server
    Scenario: Names from an earlier version are encrypted at the next start
      Given "laptop" hosts the app server holding the task "Fix login"
      And "desktop" keeps a backup of it
      And the user adds the folder "cat-photos" to the project "acme-app"
      But both were saved by an earlier version that left names readable
      When "laptop" and "desktop" start with this version
      Then no copy on "laptop" or "desktop" can be searched for them
      And the user still sees all of them
      And the log says that its earlier names were encrypted
