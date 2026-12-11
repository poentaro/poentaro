@rust-core
Feature: Sequence jump toolbar play

  Scenario: Clicking play on a selected sequence entry starts and finishes playback
    Given a wide desktop viewport for preview playback
    And a sequence-test source "A, B, B" is loaded with the disk cache workaround
    Then Selection and Play have visible playback labels
    When I select the first sequence toolbar entry
    When I choose Play from current measure
    Then sequence playback starts
    And the preview toolbar shows exactly one pause button
    And sequence playback finishes

  Scenario: The full-width preview toolbar stays in one row when resized
    Given a wide desktop viewport for preview playback
    And a sequence-test source "A, B, B" is loaded with the disk cache workaround
    Then Selection and Play have visible playback labels
    And the preview toolbar spans the workspace above both panes
    When I resize the desktop window to 600px
    Then all playback controls fit in the preview toolbar
    And the preview toolbar spans the workspace above both panes
    When I restore the wide desktop viewport
    Then Selection and Play have visible playback labels

  Scenario: Playback controls stay reachable in a narrow fullscreen preview
    Given a 320px viewport for preview playback
    And a sequence-test source "A, B, B" is loaded with the disk cache workaround
    When I select the first entry in the Sequence drawer
    And I enter fullscreen preview
    Then all playback controls fit in the preview toolbar
    When I toggle the metronome in the preview toolbar
    Then the metronome is enabled in the preview toolbar
    When I choose Play from current measure
    Then sequence playback starts
    And the preview toolbar shows exactly one pause button
    When I pause score playback from the toolbar
    Then sequence playback finishes
