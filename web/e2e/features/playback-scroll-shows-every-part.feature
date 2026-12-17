Feature: Playback scrolls to show every part's cursor

  Scenario: Playback reaching a new system shows all of its parts
    Given an 8-part score is open in a window 700 pixels tall
    And the Play All button becomes enabled once the soundfont loads
    When I click the Play All button
    Then playback reaches system 2 with all 8 cursors in view

  Scenario: Playback shows as many parts as fit when the preview is too short
    Given an 8-part score is open in a window 400 pixels tall
    And the Play All button becomes enabled once the soundfont loads
    When I click the Play All button
    Then playback reaches system 2 with as many cursors in view as fit

  Scenario: Notes tied from earlier systems don't hold playback back there
    Given an 8-part score with all parts but one tied throughout is open in a window 400 pixels tall
    And the Play All button becomes enabled once the soundfont loads
    When I click the Play All button
    Then playback reaches system 3 with as many cursors in view as fit
