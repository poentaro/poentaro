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

  Scenario: The preview follows the taps instead of the written rhythm
    Given "the two-part rhythm practice score" is loaded
    When I plain-click the bar number for measure 0
    Then the play-measure button becomes enabled once the soundfont loads
    When I open the "Record Rhythm" dialog
    And I start recording
    Then the written rhythm preview is shown
    When I click the score preview 2 times after the count-in
    Then the dialog's preview no longer reads as the written rhythm

  Scenario: Recording a part with nothing written, in a score with an alternative lyric line
    Given "a score with an alternative lyric line" is loaded
    When I plain-click the bar number for measure 0
    Then the play-measure button becomes enabled once the soundfont loads
    When I open the "Record Rhythm" dialog
    And I start recording
    And I tap Space 2 times after the count-in
    Then the captured rhythm preview is shown

  Scenario: Record a take over a slurred passage
    Given "a score with a slurred melody" is loaded
    When I plain-click the bar number for measure 0
    Then the play-measure button becomes enabled once the soundfont loads
    When I open the "Record Rhythm" dialog
    And I start recording
    And I tap Space 2 times after the count-in
    Then the captured rhythm preview is shown

  Scenario: Playing a captured rhythm follows the cursor across systems
    Given "the two-part rhythm practice score" is loaded
    When I select both measures for rhythm recording
    Then the play-measure button becomes enabled once the soundfont loads
    When I open the "Record Rhythm" dialog
    And I start recording
    And I tap Space 1 times after the count-in
    And I stop recording
    Then playing the rhythm scrolls to the active cursor

  Scenario: A slur across the selection edge allows recording and applying
    Given "a score with a slur across two measures" is loaded
    When I plain-click the bar number for measure 0
    Then the play-measure button becomes enabled once the soundfont loads
    When I open the "Record Rhythm" dialog
    And I start recording
    And I tap Space 1 times after the count-in
    And I stop recording
    Then I can apply the take across the slur

  Scenario: A slightly early Space tap lands on the first beat
    Given the bar-number-click test fixture is loaded
    When I plain-click the bar number for measure 0
    Then the play-measure button becomes enabled once the soundfont loads
    When I open the "Record Rhythm" dialog
    And I start recording
    And I tap Space 200 milliseconds before the first beat
    And I tap Space 20 milliseconds before the first beat
    Then the captured rhythm preview is shown

  Scenario: Recording continues after the last written measure
    Given "the two-part rhythm practice score" is loaded
    When I plain-click the bar number for measure 0
    Then the play-measure button becomes enabled once the soundfont loads
    When I open the "Record Rhythm" dialog
    And I start an unrestricted recording
    And I tap Space after the score audio ends
    And I stop recording
    Then applying the take adds a third measure
