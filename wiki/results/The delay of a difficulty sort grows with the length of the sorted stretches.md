---
type: result
summary: At fixed exposure on six algorithmic tasks with small transformers, the delay of the grokking transition grows with the length of the sorted stretches, setting in at about 22 steps on modular addition modulo 97.
rigor: empirical
provenance: published
source: "[[kotte2026order]]"
locator: "Section 5.3, Table 3"
about: ["[[Grokking]]", "[[Curriculum learning]]"]
assumes: ["[[Algorithmic reasoning tasks]]", "[[AdamW]]"]
models: ["[[Modular arithmetic tasks]]"]
architectures: ["[[Transformers]]"]
unreported: [initialization]
review: draft
---

> [!notation]
> - $\kappa$ — the number of epochs per block of the sorted stream; the source writes it `K`.

On the six algorithmic tasks of [[A difficulty sort blocks grokking at fixed exposure]], the training data is cut into blocks of $\kappa$ epochs, each block holding every example exactly $\kappa$ times sorted by difficulty, so that exposure is equal at every block boundary while the duration of each sorted stretch grows with $\kappa$; the controls are the same blocks shuffled inside, and blocks whose difficulty levels come in random order. The transition time rises with $\kappa$ on every task, in both directions, while the block-shuffled streams stay within $1.1\times$ of $\kappa=1$. Random level order delays the transition too, so a monotone easy-to-hard direction is not needed. On modular addition modulo 97 the onset on the block grid is $\kappa=3$ easy-to-hard, sorted stretches of 18 to 28 steps (hard-to-easy: $\kappa=4$, 9 to 37 steps; random level order: $\kappa=16$), and a finer sweep that sorts chunks of a few steps inside shuffled epochs places the $2\times$ crossing at 22.3 steps (95% bootstrap interval $21.3$ to $24.5$). Sweeping Adam's first-moment timescale from 2 to 200 steps ($\beta_{1}$ from 0.5 to 0.995) does not move the onset, which refutes the hypothesis that a sorted stretch hurts once it outlasts that timescale, although it changes the size of the delay; changing the second-moment decay from 0.98 to 0.9 leaves the onset at $\kappa=3$, while $0.999$ moves it to $\kappa=4$. Weight decay moves the onset more: on modular addition modulo 97 the shortest harmful stretch shrinks from 37 steps at weight decay $0.3$ to $6$ at weight decay $3$, and on modular multiplication it is 74 steps at weight decay $1$ and more than 147 at weight decay $0.3$.

```quote
At fixed exposure the delay grows with the length of the sorted stretches on every task, and on mod-97 addition it sets in at stretches of about 22 steps. Sorting within blocks of $K$ epochs interpolates between the epoch sort ($K=1$) and the global sort: each block holds every example exactly $K$ times, sorted by difficulty, so exposure is equal at every block boundary while the duration $KE$ of each sorted stretch grows. [...] On every task $t^{*}$ rises with $K$ (Figure 2, Table 3; trend tests in Appendix E), while block-shuffled streams stay within 1.1$\times$ of $K=1$. Random level order delays the transition too, so a monotone easy-to-hard direction is not needed for the delay. On mod-97 addition the onset (Box 1) on the block grid is $K=3$, sorted stretches of 18–28 steps. A finer sweep, which sorts chunks of $s$ steps inside shuffled epochs with five seeds, places the $2\times$ crossing at 22.3 steps (95% bootstrap interval 21.3–24.5; Appendix E).
```

## Method

The onset is the smallest $\kappa$ at which the transition time is at least twice that of the block-shuffled stream with the same $\kappa$ and optimizer settings, with lower bounds from censored runs counted. The sweep runs the block length over a grid of epochs per block, from 1 epoch up to the whole run (the largest $K$ is the global sort), on all six tasks in both directions, with three or five seeds per cell and evaluation every 25 steps; a finer chunk sweep on modular addition modulo 97 sorts chunks of a few steps inside shuffled epochs. The optimizer sweep repeats the modular-addition sweep with Adam's first-moment decay from 0.5 to 0.995, weight decays from 0.3 to 3, and the learning rate varied at fixed product of learning rate and weight decay.

## Remarks

- The source had predicted from the windows of Adam's second moment and of weight decay that a harmful stretch would last 100 to 3,000 steps; the measured 22.3 steps are well below both, and the source does not derive which timescale sets it.
- Changing the learning rate at fixed product of learning rate and weight decay, and so at fixed weight-decay memory, also moves the onset, so the product does not set it alone.
- The onsets are read on grids; the source gives bootstrap intervals for them in its Appendix E.
