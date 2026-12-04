Feature: Re-enter Pitches

  Scenario: Pressing 0 turns the current note into a rest
    Given the bar-number-click test fixture is loaded
    When I plain-click the bar number for measure 0
    And I open the "Re-enter Pitches" dialog
    And I start entering pitches
    And I press "0" while entering pitches
    And I finish entering pitches
    Then the editor source contains "[M] 0 2 3 4"

  Scenario: The pitch keys follow a Jankó layout
    Given the bar-number-click test fixture is loaded
    When I plain-click the bar number for measure 0
    And I open the "Re-enter Pitches" dialog
    And I start entering pitches
    And I type the pitch keys "w s r j"
    And I finish entering pitches
    Then the editor source contains "[M] 1# 2 4 1'"

  Scenario: The pitch keyboard shows two staggered rows
    Given the bar-number-click test fixture is loaded
    When I plain-click the bar number for measure 0
    And I open the "Re-enter Pitches" dialog
    And I start entering pitches
    Then the pitch keyboard rows are "W E R T Y U I O P" and "A S D F G H J K L ;"
    And the pitch key "W" previews "sharp 1"
    And the pitch key "A" previews "1"
