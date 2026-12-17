Feature: Export video

  @smoke
  Scenario: Exporting a score with every part shown makes a portrait MP4 with sound
    Given the two-part video export source is loaded
    And the video export status is recorded
    When I choose "Video" from the export menu
    And I choose the "Portrait 9:16" video shape
    Then the video dialog plays a 1080 by 1920 video lasting about 11 seconds
    And the video export status said "Making the video…" with the time made and a percentage
    When I download the video
    Then the downloaded video is an MP4 named "test.mp4"

  Scenario: Exporting one part leaves out the hidden one and counts in over its rests
    Given the two-part video export source is loaded
    And I hide part "M" before exporting the video
    When I choose "Video" from the export menu
    And I choose the "Portrait 9:16" video shape
    Then the video dialog plays a 1080 by 1920 video lasting about 7 seconds
    When I download the video
    Then the downloaded video is an MP4 named "test (Harmony).mp4"

  Scenario: A landscape video is wider than it is tall
    Given the two-part video export source is loaded
    When I choose "Video" from the export menu
    And I choose the "Landscape 16:9" video shape
    Then the video dialog plays a 1920 by 1080 video lasting about 11 seconds

  Scenario: Cancelling an export closes the dialog and leaves exporting available
    Given the two-part video export source is loaded
    When I choose "Video" from the export menu
    And I choose the "Portrait 9:16" video shape
    And I cancel the video export
    Then the video dialog is closed
    When I choose "Video" from the export menu
    And I choose the "Portrait 9:16" video shape
    Then the video dialog plays a 1080 by 1920 video lasting about 11 seconds
