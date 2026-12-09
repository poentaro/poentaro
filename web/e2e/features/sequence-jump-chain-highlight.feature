Feature: Sequence entry highlights only its own occurrence

  Scenario Outline: Expanded order highlights the clicked occurrence of a repeated section in <notation>
    Given a sequence chain "A, B, C, A" over sections "A", "B", "C" is seeded for chain highlight
    When the app loads with the chain-highlight sequence toolbar ready
    And the chain-highlight preview opens in Expanded order with "<notation>" notation
    And I click the final sequence entry in the chain-highlight toolbar
    Then only the final occurrence of "A" is highlighted in the chain-highlight "<notation>" preview

    Examples:
      | notation |
      | Numbered |
      | Violin   |
