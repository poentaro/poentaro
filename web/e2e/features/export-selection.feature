Feature: Export the selected measures

  Scenario: Nothing selected offers only the whole score
    Given the four-measure selection export source is loaded
    When I open the export menu, as seen in export selection
    Then the export menu has no section for selected measures

  Scenario: The measure under the cursor gets its own section in the export menu
    Given the four-measure selection export source is loaded
    And the cursor is in measure 3, as seen in export selection
    When I open the export menu, as seen in export selection
    Then the "Measure 3" section offers "PDF, WAV, MIDI, MP3, Video"

  Scenario: Exporting the selected measures as MIDI keeps only their notes
    Given the four-measure selection export source is loaded
    And the cursor is in measure 3, as seen in export selection
    When I export "MIDI" from the "Measure 3" section and capture the download
    Then the downloaded selection is named "test (Measure 3).mid"
    And the downloaded MIDI plays 4 notes

  Scenario: Exporting the selected measures as a video gives them a count-in of their own
    Given the four-measure selection export source is loaded
    And the cursor is in measure 3, as seen in export selection
    When I choose "Video" from the "Measure 3" section of the export menu
    And I choose the "Portrait 9:16" video shape
    Then the video dialog plays a 1080 by 1920 video lasting about 5 seconds
    When I download the video
    Then the downloaded video is an MP4 named "test (Measure 3).mp4"
