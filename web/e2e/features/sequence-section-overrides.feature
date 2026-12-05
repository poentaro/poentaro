Feature: A sequence entry overrides its section's directives for one occurrence

  Scenario: The last chorus shows its own annotation, label and key in Expanded order
    Given a score whose "Chorus" annotation is "Softly" and whose sequence ends with "Chorus SET { annotation \"Key change\", label \"Last chorus\", key: + 2 }"
    When the app loads the section-overrides score
    Then the preview shows the text "Softly" once
    And the preview shows the text "Key change" once
    And the preview shows the text "Last chorus" once
    And the preview shows the text "1=D" once

  Scenario: Written order keeps the score's own directives
    Given a score whose "Chorus" annotation is "Softly" and whose sequence ends with "Chorus SET { annotation \"Key change\", label \"Last chorus\", key: + 2 }"
    When the app loads the section-overrides score
    And I switch the section-overrides preview to Written order
    Then the preview shows the text "Softly" once
    And the preview shows no text "Key change"
    And the preview shows no text "Last chorus"
    And the preview shows no text "1=D"
