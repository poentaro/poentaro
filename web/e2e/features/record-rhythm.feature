Feature: Record Rhythm

  Scenario: The dialog shows the measures being recorded until a take replaces them
    Given the bar-number-click test fixture is loaded
    When I plain-click the bar number for measure 0
    Then the play-measure button becomes enabled once the soundfont loads
    When I open the "Record Rhythm" dialog
    Then the written rhythm preview is shown
    When I start recording
    Then the written rhythm preview is shown
    When I tap Space 4 times after the count-in
    Then the captured rhythm preview is shown
    When I stop recording
    Then the captured rhythm preview is shown
