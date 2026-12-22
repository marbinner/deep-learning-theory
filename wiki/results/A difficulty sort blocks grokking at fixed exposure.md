---
type: result
summary: On six algorithmic tasks with small transformers, a global difficulty sort of the training data blocks the grokking transition within the step budget on four of the six tasks, at exposure equal to a shuffled stream.
rigor: empirical
provenance: published
source: "[[kotte2026order]]"
locator: "Section 5.1, Table 1"
about: ["[[Grokking]]", "[[Curriculum learning]]"]
assumes: ["[[Algorithmic reasoning tasks]]", "[[AdamW]]"]
models: ["[[Modular arithmetic tasks]]"]
architectures: ["[[Transformers]]"]
unreported: [initialization]
review: draft
---

On six algorithmic tasks (addition and multiplication modulo 97, the composition of permutations of five elements, 4-digit addition, sorting 8 elements, and the greatest common divisor over $[1,1000]$), each trained on a small transformer with [[AdamW]], the transition time is the first evaluation step at which validation accuracy reaches $0.9$ [[Grokking]]. Every example of the training set is seen equally often in every arm, in the tiled stream of the sort and in the random permutation of the same multiset; only the order of the stream differs. Then a single global sort of the training set by task difficulty, ascending or descending, blocks the transition within the step budget on four of the six tasks: no sorted seed of modular addition modulo 97, of multiplication modulo 97, of the permutation composition, or of 4-digit addition crosses $0.9$, in either direction. On sorting 8 elements and on the greatest common divisor the sort delays the transition $7.5\times$ to $61\times$, and a stratified log-rank test rejects equal survival of the sorted and the shuffled arms.

```quote
With every example seen equally often, a difficulty sort still prevents the transition within the budget on four of the six tasks. Table 1 holds per-example exposure equal across arms (exactly in Group B, up to a truncated tail in Group A; §4) and varies only the sequence. Every shuffled run reaches the transition, while no sorted seed of the two modular tasks, $S_{5}$ or 4-digit addition crosses 0.9 within the budget, in either direction; on sort-8 and GCD the sort delays the transition 7.5–61$\times$. A stratified log-rank test rejects equal survival of the sorted and shuffled arms
```

## Method

The training set of each task is tiled to the full step budget so that every example appears equally often, then sorted once by a task-specific difficulty key (ascending or descending, ties broken at random) and drawn as sequential batches; the control applies a random permutation to the same multiset. Group A (two-layer transformer, width 128) runs 100K steps with AdamW at learning rate $10^{-3}$ and weight decay $1$; Group B (four-layer transformer, width 256) runs 50K steps at $3\times 10^{-4}$ and weight decay $0.1$. Each cell is run with five seeds, evaluation every 25 steps. "Never" means right-censored at the budget: the run may cross later.

## Remarks

- The delay cannot come from exposure counts, which are equal in the two arms, but a global sort equalizes exposure over the run, not over each stretch of it; the block-length sweep of the source varies the stretch length at fixed exposure and is what separates the two.
- Not crossing $0.9$ does not always mean chance accuracy: sorted 4-digit addition peaks at $0.89$.
- The main difficulty of the permutation task is a function of the label, so its global sort is also class-incremental; the source reports that input-side keys also block or strongly delay it.
- Group B is fast learning rather than grokking in the strict sense: its shuffled runs cross $0.9$ validation accuracy before their training accuracy reaches $0.99$.
- The source writes the transition time as `t^*`; this note says the transition time in words, because `t^*` is not a symbol of this wiki.
- A longer budget does not rescue the censored arms of this experiment, but a switch to shuffled data after the budget does, for 22 of the 24 switched runs; a later transition can still not be excluded.
- The weight norm does not explain the block. On addition modulo 97, at the step at which the shuffled runs generalize, the norm is 52.0 in these and 47.1 and 48.0 in the globally sorted runs, which have not generalized (Appendix J, two seeds for each arm). So a norm as low as that of the shuffled runs is not enough, which bears on [[Grokking comes from a weight norm that starts too high and has to fall to a critical value]] and on [[With weight decay the grokking delay is the time of a slow drift to smaller norm along solutions that already fit]]. It is not listed against them, because most of the runs that never generalize do not fit the whole training set either (Section 5.6).
