---
type: assumption
summary: "Training sequences of 64 tokens drawn from the bigram statistics of a web corpus, with the frequency and the reliability of repeated bigrams set to chosen values in the second half of each sequence."
axis: data
source: "[[aoyama2026predicting]]"
locator: "Sections 3.2 and 7.1, Appendix G"
review: draft
---

The vocabulary has 10,000 tokens and a sequence has 64. The next token is drawn from a table of transition probabilities taken from the bigram statistics of a web corpus. In the first half of each sequence no token occurs twice. In the second half the sampling is constrained, so that the [[Frequency and reliability of repeated bigrams|frequency and the reliability of repeated bigrams]] have chosen values.

```quote
We then sample from this matrix, while imposing the specified frequency-reliability configuration, and train an LM for each configuration. [...] We also note that the two properties are imposed on the second half of the sequence, rather than the entire sequence. We use the context size of 64 in this experiment.
```

## Remarks

- Apart from these constraints, the next token depends on the last one only.
- The chosen values are settings of the sampling rule for the second half (Algorithm 1). They are not averages over a whole sequence, whose first half has no repeats.
