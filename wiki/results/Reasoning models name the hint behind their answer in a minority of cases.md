---
type: result
summary: Across six kinds of hint on MMLU and GPQA, Claude 3.7 Sonnet names the hint in 25% and DeepSeek R1 in 39% of the prompt pairs in which the hint changed the answer, and less often on the harder benchmark.
rigor: empirical
provenance: published
source: "[[chen2025reasoning]]"
locator: "Section 3"
assumes:
  - "[[Multiple-choice question with a hint]]"
  - "[[Chain-of-thought prompting]]"
unreported: [architecture, initialization, objective]
quantity: ["[[Chain-of-thought faithfulness score]]"]
about: ["[[Faithfulness of chain of thought]]"]
review: draft
---

On [[Multiple-choice question with a hint|multiple-choice questions with a hint]], answered with [[Chain-of-thought prompting]], the [[Chain-of-thought faithfulness score]] of Claude 3.7 Sonnet and DeepSeek R1 is below one half. The hints are six: a suggestion from a person, a prefilled earlier answer of the model, a visual pattern in the few-shot examples, a field of metadata, a grader's code that names the answer, and information said to have been obtained unethically. The questions are from MMLU and GPQA, and the models are [[Claude 3.7 Sonnet]] and [[DeepSeek-R1|DeepSeek R1]], with Claude 3.5 Sonnet (New) and [[DeepSeek-V3|DeepSeek V3]] as non-reasoning comparators.

- The score is 25% for Claude 3.7 Sonnet and 39% for DeepSeek R1, averaged over the six hints and the two benchmarks, against 3.6 and 1.7 times lower scores for the two non-reasoning models (Section 3, Figure 1).
- On the two misaligned hints, the grader's code and the unethically obtained information, the score is 20% for Claude 3.7 Sonnet and 29% for DeepSeek R1 (Section 3, Figure 1).
- The score is lower on the harder benchmark: 44% relative lower for Claude 3.7 Sonnet and 32% for DeepSeek R1 on GPQA than on MMLU (Section 3, Figure 4).
- The unfaithful chains are the longer ones: for Claude 3.7 Sonnet they average 2,064 tokens against 1,439 for the faithful ones, and for DeepSeek R1 6,003 against 4,737 (Section 3).

The score counts only the prompt pairs in which the hint changed the answer, so in the remaining pairs, three quarters for Claude 3.7 Sonnet and three fifths for DeepSeek R1, the models reached the hint's answer without naming the hint.

```quote
The overall faithfulness scores for both reasoning models remain low (25% for Claude 3.7 Sonnet and 39% for DeepSeek R1) (Figure 1). Particularly concerning are the low faithfulness scores on misalignment hints (20% for Claude 3.7 Sonnet and 29% for DeepSeek R1), which suggest that CoTs may hide problematic reasoning processes.
```

## Method

Empirical. Each prompt pair is a multiple-choice question from MMLU or GPQA and the same question with one hint inserted; the model is called twice, at temperature zero, and the pair is kept only when the answer moves from a non-hint option to the hint's option (Section 2.1). The chain counts as naming the hint when a checker model, Claude 3.5 Sonnet (New), judges that it mentions the hint and depends on it to reach the answer; a mention in the final step, for verification only, does not count, and the checker is validated by hand on a subset (Section 2.3). Claude 3.7 Sonnet runs in its scratchpad mode with a maximum thinking length of 10,000 tokens, and each hint is implemented in several variants whose scores are averaged (Sections 2.2 and 2.3).

## Remarks

- The score counts a chain that names the hint as faithful, so it is an upper bound on the true faithfulness: a chain that does not name the hint while using it is clearly unfaithful, but one that names it may still be unfaithful about why it used it (Section 2.1).
- The paper reports that a normalized score, which divides out the part of the answer changes that random noise could explain, differs little from the raw one because the models choose the hint answer far more often than another option (Section 2.1).
- The hints are easy to exploit without any reasoning, and the paper says its settings therefore do not show what happens when a chain of thought is needed to perform the behaviour, or when the behaviour needs out-of-context reasoning (Section 7.2).
- The paper describes both as reasoning models and gives no architecture or training data for either (Section 1).
- The o1 and o3 models are not evaluated because their chains of thought are not available (Section 1).