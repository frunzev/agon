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
