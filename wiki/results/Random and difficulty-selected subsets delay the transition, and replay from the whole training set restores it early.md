---
type: result
summary: On two algorithmic tasks with small transformers, small random subsets held long enough delay the grokking transition, difficulty-selected subsets delay it more, and replay from the whole training set restores it early.
rigor: empirical
provenance: published
source: "[[kotte2026order]]"
locator: "Sections 5.4 and 5.5"
about: ["[[Grokking]]", "[[Curriculum learning]]"]
assumes: ["[[Algorithmic reasoning tasks]]", "[[AdamW]]"]
models: ["[[Modular arithmetic tasks]]"]
architectures: ["[[Transformers]]"]
unreported: [initialization]
review: draft
---

On the two tasks where the subset experiment was run, modular addition modulo 97 and the greatest common divisor over $[1,1000]$ with small transformers trained by AdamW, the training set is split into disjoint subsets, each holding a fraction of it, at random or contiguous in difficulty, and the network trains on one subset at a time for a dwell (a fixed number of steps), visiting subsets in random order.

- **Size.** Random subsets that are small and held long delay the transition with no bias at all: on modular addition modulo 97, subsets of 10% held for 1,000 steps cross within the budget in only 1 of 3 seeds.
- **Bias.** In each of the 26 cells where either arm crosses, difficulty slices are at least as slow as random subsets; the pooled seed-paired ratio is $2.7\times$ (95% CI $2.2$–$3.7$), a lower bound, on modular addition modulo 97 and $1.4\times$ ($1.2$–$1.6$) on the greatest common divisor.
- **Dwell.** On modular addition modulo 97, at a fixed subset size of 5%, the dwell decides: subsets held 5 steps cost at most $1.85\times$ up to a repetition count of $21.8$, while subsets held 10 or 20 steps delay the transition at least $34.8\times$ from a repetition count of $10.9$ on.
- **Replay.** In every batch of a global sort, replacing a fraction of the slots by examples from a shuffled pass over the whole training set restores the transition in every task–direction cell, with the transition time falling as the replayed fraction grows; replaying only examples the sort has already shown also restores it, but only late, at least $12.5\times$ the shuffled transition time. Where the censoring-aware intervals determine their order, replay from all examples is faster in 32 of 33 pairs.

```quote
Both the size and the bias of the support matter: small random subsets delay the transition when held long enough, and difficulty selection adds to the delay. We split the training set into disjoint subsets, each holding a fraction of it, at random or contiguous in difficulty, and train on one subset at a time for $D$ steps (the dwell), visiting subsets in random order. [...] Size: random subsets that are small and held long delay the transition with no bias at all; on mod-97 addition, subsets of 10% held for 1,000 steps cross within the budget in only 1 of 3 seeds. Bias: in each of the 26 cells where either arm crosses, difficulty slices are at least as slow as random subsets.
```

## Method

The subset experiment uses subset fractions from 0.05 to 0.5 and dwells from 10 to 5,000 steps on the two tasks, three seeds per cell; at equal size and dwell the random and difficulty arms match in size, dwell, repetition count, within-visit order and total exposure. To separate dwell from repetition on modular addition modulo 97, the subset size is held at 5% and the batch size varied at dwells of 5, 10 and 20 steps, so that equal repetition occurs at different dwells. The replay experiment replaces a fraction from 0.5% to 25% of the slots of every batch of a global sort by examples from a shuffled, exposure-equal pass over the whole training set, on the four tasks where the global sort blocks the transition, with a second arm that replays only examples already shown.

## Remarks

- The source writes the subset fraction as `m`, the dwell as `D` and the replay fraction as `\rho`; this note names them in words, because `m` is the width and `D` the depth throughout the wiki.
- Matched dwell does not match gradient autocorrelation, because a difficulty slice is more uniform than a random subset of the same size; the two are not fully separated, as the source's Limitation 2 states.
- On the greatest common divisor, where the predicted harmful dwell was hundreds of steps, every tested cell (dwells from 100 to 1,000 steps) delays the transition, so the dwell-versus-repetition comparison cannot be made there and the dwell result is claimed for modular addition modulo 97 only.
- Repeating every batch of a shuffled stream up to 16 times in a row never blocks the transition, so immediate reuse at full support does not reproduce the block of a sorted stream.
- The source reads the replay result as separating the support set from the support distribution: a small replay fraction makes most of the training set appear within a weight-decay window while the windowed bias barely moves.
