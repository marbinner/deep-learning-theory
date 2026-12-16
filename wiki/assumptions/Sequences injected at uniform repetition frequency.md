---
type: assumption
axis: data
summary: Each injected sequence is repeated uniformly every m training steps from a random offset, replacing one sequence of the corpus stream.
source: "[[huang2024demystifying]]"
locator: "Section 3"
review: draft
---

The training stream contains each injected sequence at a uniform repetition interval: every injected sequence is repeated every $r$ steps from a random offset, replacing one sequence of the corpus stream at that point, and it is the only occurrence of that sequence in the corpus. The condition says nothing about what is repeated or how the rest of the stream is built; it fixes only the evenness of the repetition.

```quote
For the treatment model $\mathcal{M}^{(X)}$, we minimally alter $D_{[i:i+s]}$ to include a set of sequences $X$ that does not otherwise occur anywhere in $D$. Each sequence in this set is repeated uniformly every $m$ steps from a random offset, replacing the sequence at that point in $D$, until training step $i+s$.
```

> [!notation]
> - $r$ — the repetition interval of an injected sequence, in training steps: the sequence recurs every $r$ steps. The source writes it `m`, which the wiki reserves for a width, so this note writes the interval $r$.

## Remarks

- The condition is about the repetition schedule alone: the source's protocol fixes the interval in steps (line 61), while its Section 4.3 runs repeat each injected sequence every 50K or 10K examples and hand-select frequencies of about every 10K to 100K examples; the source varies the interval and the batch size, but never the unevenness of the schedule.
- A blocked schedule, where the repetitions are concentrated in bursts, does not meet this condition, and neither does a schedule whose interval varies over training.