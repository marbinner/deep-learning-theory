---
type: result
summary: On GPT-2 with 124 million parameters, giving Muon's update pseudo-random or inverted singular values changes the best final validation loss by about 0.1 or less, while SGD with momentum stays more than 1 above it.
rigor: empirical
provenance: published
source: "[[shumaylov2026muon]]"
locator: "Sections 2.2 to 2.4, Figures 2 to 4; Appendices A and B"
assumes: ["[[WikiText corpus]]", "[[Next-token prediction on text]]", "[[Preconditioned spectral descent]]", "[[Muon]]", "[[Stochastic gradient descent with momentum]]"]
unreported: [initialization, objective]
architectures: ["[[Transformers]]"]
about: ["[[Steepest descent under a norm]]"]
review: draft
---

Train a [[GPT-2]] model with 124 million parameters on WikiText. Replace the update of [[Muon]], which gives every singular direction of the momentum the same weight, by other members of [[preconditioned spectral descent]], and tune the learning rate of each. The final validation losses at the best learning rate, computed from the curves of Figure 4, are

| Update of the weight matrices | Final validation loss |
| --- | --- |
| SGD with momentum | 4.45 |
| the same with the largest 1% of the singular values set to zero, the best of six truncations | 4.12 |
| Freon, $c = 0$: the singular values of the momentum, normalized | 3.67 |
| Freon, $c = 1/4$ | 3.38 |
| Freon, $c = 1/3$ | 3.34 |
| Freon, $c = 1/2$, which is Muon's update | 3.27 |
| Muon | 3.28 |
| Freon, $c = 2/3$: inverted order | 3.29 |
| Freon, $c = 3/4$: inverted order | 3.32 |
| Freon, $c = 1$: inverted values | 3.38 |
| Kaon: pseudo-random values | 3.33 |

So the best loss depends little on which values replace the singular values. It is clearly higher when the singular values are kept, or when only the largest are removed. On a second task, a NanoGPT run of about 1,900 steps averaged over three seeds, Muon, Kaon and Freon with $c = 2/3$ and $c = 3/4$ end between 3.34 and 3.36 at their best learning rates.

```quote
almost all Freon updates with $c>0$ performed remarkably similarly, provided large singular values were sufficiently suppressed. [...] TruncatedSGD improves over SGD but fails to close the gap to Muon – suppressing large singular values is necessary but not sufficient. (b) Kaon closely matches Muon despite replacing singular values with random noise. (c) Freon with $c\approx 2/3$ closely matches Muon
```

> [!notation]
> - $c$ — the exponent of Freon: each singular value is raised to the power $1 - 2c$.

## Method

- **GPT-2.** 12 layers, 12 heads, width 768; context of 512 tokens, batches of 8, gradients clipped at norm 1, a constant and then linearly falling learning rate after a warm-up of 5% of the steps. Between 8 and 10 learning rates were tried for each method. Momentum is 0.9 for SGD and its truncated versions and 0.95 for the others. The truncated updates are rescaled to the norm that they had before. Muon, Kaon and Freon use five matrix iterations. The runs have about 14,000 steps (step 3,594 is a quarter of training, Figure I.8). The source reports no seeds and no error bars for this sweep.
- **NanoGPT.** For each method a grid of 16 pairs of learning rates, one for the matrices and one for the other parameters, with one seed. Then the best pair is scaled up and down with three seeds. The source does not state the size of the model or the data.

## Remarks

- **The numbers come from the figure.** The source prints no table. They were computed for this note from the coordinates of the curves in the PDF and rounded to two decimals. The two implementations of Muon's own update, Muon and Freon with $c = 1/2$, differ by about 0.02, which is as much as the difference between $c = 1/2$ and $c = 2/3$. The order of these two is therefore not established.
- The caption of Figure 4 and the abstract say that the best exponent lies above $1/2$. In the sweep the lowest loss is at $c = 1/2$. What speaks for larger exponents in the source is the fall of the loss after a single step, and it finds that the best exponent by this measure changes from batch to batch.
- Removing the largest singular values does not always help. With 0.1% or 0.5% of them set to zero the best loss is 4.52 or 4.64, which is above that of SGD without truncation.
- Muon's sweep has a narrower range of good learning rates. At a learning rate of 0.03 its loss is about 6, while Kaon and Freon with $c \ge 2/3$ stay near 3.4 to 3.5.
- SGD and Freon with $c = 0$ use the same singular values but differ in the normalization of the step and in the momentum. Their gap of 0.8 therefore does not come from the shape of the spectrum.
- The caption gives the size of WikiText-2 as 118 million tokens, which is close to that of [[WikiText-103]]. The source does not explain it.
- An equal validation loss does not mean that the optimizers select the same solution. The source measures no margin and no other property of the solution.
