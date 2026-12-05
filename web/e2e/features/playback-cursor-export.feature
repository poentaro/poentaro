Feature: Playback cursor follows export playback

  Scenario Outline: Playing the inline <format> export highlights the sounding note and lyric
    Given the playback-cursor export test fixture is loaded
    When I open the export menu and choose "<format>"
    Then the inline audio player is visible with a blob src, as seen in playback cursor export
    When I play the inline audio player
    Then the first note shows the playback cursor highlight
    And its lyric shows a red background behind black text
    When I pause the inline audio player
    Then the lyric background clears

    Examples:
      | format |
      | WAV    |
      | MP3    |
