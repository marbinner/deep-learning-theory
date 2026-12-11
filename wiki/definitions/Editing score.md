---
type: definition
kind: quantity
summary: The editing score of a model edit is the harmonic mean of its efficacy, paraphrase success and neighbourhood success, so that a method that fails on any one of them scores low.
source: "[[meng2023mass]]"
locator: "Section 5.2.2"
review: draft
---

The **editing score** of a model edit is the harmonic mean of three proportions. **Efficacy success** is the fraction of edited facts for which the new object has higher probability than the true object. **Paraphrase success** is the same fraction on rephrasings of the prompt, and measures generalization. **Neighbourhood success** is the fraction of prompts about distinct but related subjects on which the true object still has higher probability than the new one, and measures specificity.

```quote
Efficacy Success (ES) evaluates editing success and is the proportion of cases for which the new object $o_{i}$’s probability is greater than the probability of the true real-world object $o_{i}^{c}$: [...] Paraphrase Success (PS) is a generalization measure
defined similarly, except $G$ is prompted with rephrasings of the original statement.
For testing specificity, Neighborhood Success (NS) is defined similarly, but we check the probability $G$ assigns to the correct answer $o_{i}^{c}$ (instead of $o_{i}$), given prompts about distinct but semantically-related subjects (instead of $s_{i}$).
Editing Score (S) aggregates metrics by taking the harmonic mean of ES, PS, NS.
```

## Remarks

The source writes the score as `S`; this note writes the name out because $S$ is the wiki's training sample. [[meng2022locating]] uses the same three components and calls their harmonic mean the score, and reports efficacy and paraphrase as percentages of facts and neighbourhood success as a percentage of prompts.
