---
type: definition
kind: quantity
summary: "Two statistics of token sequences: the share of tokens that already occurred in the context, and the probability that such a token is followed by what followed it before."
source: "[[aoyama2026predicting]]"
locator: "Section 7.1 and Appendix F"
review: draft
---

In a set of token sequences, look at the tokens that already occurred earlier in the same sequence.

- The **frequency** $p_{\mathrm{rep}}$ is the share of all tokens that are such repeats. A repeat is an opportunity to use [[Induction heads|induction]].
- The **reliability** $p_{\mathrm{ind}}$ is the probability that a repeat is followed by the token that followed it before. It is the chance that induction gives the right answer.

Their product is the share of tokens at which a repeated pair is completed.

```quote
Frequency measures the relative frequency at which [...] It is simply the proportion of tokens in a given dataset that complete [...] sequence as the second occurrence of
```

> [!notation]
> - $p_{\mathrm{rep}}$ — the frequency: the share of tokens that occurred earlier in the sequence.
> - $p_{\mathrm{ind}}$ — the reliability: the probability that a repeated token is followed by its earlier successor.

## Remarks

- In natural text both grow with the length of the sequence. With the GPT-2 tokenizer on a web corpus the source measures a frequency of 0.17 and a reliability of 0.07 at 64 tokens, and 0.46 and 0.14 at 1024 tokens (Appendix L, Table 8).
- Neither statistic says how far apart the two occurrences are.
