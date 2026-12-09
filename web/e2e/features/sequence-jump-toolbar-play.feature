Feature: Sequence jump toolbar play

  Scenario: Clicking play on a selected sequence entry starts and finishes playback
    Given a wide desktop viewport for preview playback
    And a sequence-test source "A, B, B" is loaded with the disk cache workaround
    Then Selection and Sequence have visible playback labels
    When I select the first sequence toolbar entry
    Then the sequence playback button aria-label says "Play sequence from Measure 1"
    And the play-from-current-measure button becomes enabled once the soundfont loads
    When I click the play-from-current-measure button
    Then the play-from-current-measure button shows the playing state
    And the preview toolbar shows exactly one pause button
    And the play-from-current-measure button eventually stops showing the playing state

  Scenario: The desktop split preview switches to icons and back when resized
    Given a wide desktop viewport for preview playback
    And a sequence-test source "A, B, B" is loaded with the disk cache workaround
    Then Selection and Sequence have visible playback labels
    When I resize the desktop window to narrow the preview pane
    Then all playback controls fit in the preview toolbar
    When I restore the wide desktop viewport
    Then Selection and Sequence have visible playback labels

  Scenario: Playback controls stay reachable in a narrow fullscreen preview
    Given a 320px viewport for preview playback
    And a sequence-test source "A, B, B" is loaded with the disk cache workaround
    When I select the first entry in the Sequence drawer
    And I enter fullscreen preview
    Then all playback controls fit in the preview toolbar
    When I toggle the metronome in the preview toolbar
    Then the metronome is enabled in the preview toolbar
    And the play-from-current-measure button becomes enabled once the soundfont loads
    When I click the play-from-current-measure button
    Then the play-from-current-measure button shows the playing state
    And the preview toolbar shows exactly one pause button
