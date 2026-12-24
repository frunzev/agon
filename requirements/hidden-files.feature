Feature: Hidden files

  Rule: A user chooses which files agents cannot open

    @ui
    Scenario: A pattern typed in the list hides matching files
      Given the user opened the hidden files in Settings
      When the user adds "*.pem"
      Then "*.pem" is in the list
      And the field for the next pattern is empty

    @ui
    Scenario: A removed pattern leaves the list
      Given "*.pem" is in the hidden files
      When the user removes "*.pem"
      Then "*.pem" is no longer in the list

    @ui
    Scenario: The defaults come back in one step
      Given the user removed a default pattern and added "*.pem"
      When the user resets the hidden files to the defaults
      Then the list shows exactly the default patterns

    @ui
    Scenario Outline: A pattern that cannot work is refused
      Given the user opened the hidden files in Settings
      When the user adds "<pattern>"
      Then the app says why "<pattern>" cannot be used
      And the list does not change

      Examples:
        | pattern     |
        | secrets/**/ |
        | ../outside  |
