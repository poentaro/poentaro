Feature: Re-enter Pitches

  Scenario: Pressing 0 turns the current note into a rest
    Given the bar-number-click test fixture is loaded
    When I plain-click the bar number for measure 0
    And I open the "Re-enter Pitches" dialog
    And I start entering pitches
    And I press "0" while entering pitches
    And I finish entering pitches
    Then the editor source contains "[M] 0 2 3 4"
