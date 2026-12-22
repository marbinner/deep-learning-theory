---
type: result
summary: With the weight norm of an MLP held fixed, dividing the logits by a temperature undoes the delay that a higher norm causes, and over a grid of both the delay follows the logit scale.
rigor: empirical
provenance: published
source: "[[khanh2026logit]]"
locator: "Sections 4.1, 4.2 and 4.4; Tables 2 and 3; Appendix A"
assumes: ["[[Modular addition task]]", "[[AdamW]]", "[[Weight decay (definition)]]", "[[Full-batch training]]", "[[Cross-entropy loss]]", "[[LeCun initialization]]"]
models: ["[[Modular arithmetic tasks]]"]
architectures: ["[[Multilayer perceptron]]"]
shows: ["[[Grokking]]"]
about: ["[[Grokking]]"]
contradicts: ["[[Grokking comes from a weight norm that starts too high and has to fall to a critical value]]"]
supports: ["[[Scaling of the logits after overfitting delays generalization under the cross-entropy loss]]"]
review: draft
---

A two-layer MLP learns the [[Modular addition task|modular addition task]] modulo 59 or 97 with full-batch [[AdamW]] and the [[Cross-entropy loss|cross-entropy loss]], while its weight norm is held at a multiple of the critical norm, the norm at which free runs generalize. Raising the held norm from $1$ to $1.15$ times the critical norm multiplies the grokking time by $3.4$ at both moduli. At $1.15$ times the critical norm, dividing the logits by a fixed temperature that rises from $1$ to $1.7$ brings the grokking time back to below its value at the critical norm. The temperature that restores the scale of the logits recovers $0.83$ of the added time at modulus 59 and $0.89$ at modulus 97. Over a grid of four norms and three temperatures, the scale of the logits alone explains 97% of the variance of the logarithm of the grokking time.

```quote
Holding the total weight norm fixed and varying only this temperature slides the delay across the full range produced by raising the norm, and matching the effective logit scale back to its baseline value recovers $0.83$ (95% CI $[0.82,0.85]$) and $0.89$ ($[0.88,0.91]$) of the norm-induced delay at two moduli. Across a grid of norms and temperatures the delay collapses onto the effective logit scale, which alone explains $97\%$ of its variance while the norm dose adds $1$–$2\%$.
```

## Method

A two-layer MLP over a shared token embedding of dimension 128, with 256 hidden units and [[GELU]], is trained in full batch with learning rate $10^{-3}$ and weight decay 1 on 40% of all pairs, with 12 seeds for each cell. The weight matrices start from a Gaussian with variance one over the fan-in. The grokking time is the first step with test accuracy at least $0.90$ and the memorisation time the first with training accuracy at least $0.99$; all times are medians over the seeds. The critical norm is the median norm at the grokking step of free runs. From a fixed step on, all weight matrices are rescaled after each step by one factor so that their norm is the chosen multiple of the critical norm. The temperature is not trained and not counted in the norm. Here the norm is held from step 500 on. The scale of the logits is the mean Euclidean norm of the logit vector after division by the temperature, over all pairs and seeds, at the grokking step.

| modulus | norm $1$, temperature $1$ | norm $1.15$, temperature $1$ | norm $1.15$, temperature $1.7$ |
|---|---|---|---|
| 59 | 3,675 steps | 12,600 steps | 3,450 steps |
| 97 | 1,775 steps | 6,050 steps | 1,762 steps |

The recovered share is read off at the temperature at which the scale of the logits equals its value at the critical norm, by interpolation. The grid has norms $1$, $1.05$, $1.10$ and $1.15$ and temperatures $1$, $1.3$ and $1.7$. In least-squares fits of the logarithm of the grokking time, the norm alone explains 41% (modulus 59) and 42% (modulus 97) of the variance, and adds 2% and 1% once the scale of the logits is known. All 12 seeds generalize in every cell.

## Remarks

- The temperature acts on the delay and not on the fit: the memorisation time moves only from 175 to 200 steps at modulus 59 and from 200 to 250 at modulus 97 while the temperature rises from $1$ to $1.7$ (Section 4.4).
- The support is for the part that large logits hold up generalization after the fit. The runs have weight decay and a held norm. They do not test whether the growth of the logits delays generalization in free training.
- The scale of the logits is measured at the grokking step, so it is an outcome of the run. The source rests its causal claim on the temperature runs and calls the grid organizing evidence.
- The fit leaves differences between cells. At modulus 59, norm $1.10$ with temperature $1.3$ has a scale of $23.2$ and a grokking time of 4,600 steps; norm $1$ with temperature $1$ has $23.9$ and 3,675 steps.
- The numbers called delays in the source are grokking times, counted from the start. The source says that the norm is held from before memorisation. Its own numbers put memorisation near step 200 and the start of the hold at step 500, so under this loss the hold begins after memorisation. This is this wiki's reading.
- The result says through what the norm acts in [[Clamping the weight norm after memorisation makes grokking delay exponential in the held norm]]. As there, the networks generalize while their norm is held above the critical one, which speaks against [[Grokking comes from a weight norm that starts too high and has to fall to a critical value|the account by a critical norm]].
- A transformer without layer normalization agrees only in part (Section 4.5 and Table 8, modulus 59). At the raised norm the temperature shortens its grokking time from 16,112 to 3,462 steps, which is still 2.8 times the 1,238 steps at the critical norm. The measured scale of the logits does not follow the time: it is 208 at the critical norm, 165 at the raised norm and 177 at the highest temperature. The source reports these runs as qualitative corroboration only.
- The times are thresholds on accuracy; the test loss is not described.
