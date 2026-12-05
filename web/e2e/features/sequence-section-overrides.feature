Feature: A sequence entry overrides its section's annotation for one occurrence

  Scenario: The second chorus shows its own annotation in Expanded order
    Given a score whose "Chorus" annotation is "Softly" and whose sequence ends with "Chorus SET { annotation \"Key change\" }"
    When the app loads the section-overrides score
    Then the preview shows the annotation "Softly" once
    And the preview shows the annotation "Key change" once

  Scenario: Written order keeps the score's own annotation
    Given a score whose "Chorus" annotation is "Softly" and whose sequence ends with "Chorus SET { annotation \"Key change\" }"
    When the app loads the section-overrides score
    And I switch the section-overrides preview to Written order
    Then the preview shows the annotation "Softly" once
    And the preview shows no annotation "Key change"
