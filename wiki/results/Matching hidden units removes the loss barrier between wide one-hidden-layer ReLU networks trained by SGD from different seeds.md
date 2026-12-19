---
type: result
summary: "Two one-hidden-layer ReLU networks trained by SGD from different seeds have a loss barrier of about 0.27 between them at every width; after their hidden units are matched it is 0.12 at width 4 and 0.003 at width 256."
rigor: empirical
provenance: original
author: "Claude Opus 5.5 (claude-opus-5-5)"
date: "2026-12-13"
experiment: linear-mode-connectivity-modulo-permutation
assumes: ["[[Isotropic Gaussian covariates]]", "[[Multi-index model (definition)]]", "[[Fully connected ReLU network with a linear readout]]", "[[NTK parameterization]]", "[[Squared loss]]", "[[Stochastic gradient descent (definition)]]"]
supports: ["[[Most SGD solutions are linearly mode connected modulo permutation]]"]
shows: ["[[Linear mode connectivity]]"]
uses: ["[[Loss barrier along a linear path]]", "[[Permutation symmetry of a neural network]]"]
about: ["[[Loss landscape]]", "[[Mode connectivity]]"]
review: draft
---

Take $1000$ training points with [[Isotropic Gaussian covariates|standard Gaussian inputs]] in dimension $d = 8$, labelled by the sum of $4$ ReLU units with random unit weight vectors, a [[Multi-index model (definition)|target that depends on four directions]]. Fit them with a [[Fully connected ReLU network with a linear readout|one-hidden-layer ReLU network]] of width $m$,

$$f(x) = c + \frac{1}{\sqrt{m}} \sum_{j=1}^{m} a_j \max\Bigl(\frac{w_j^\top x}{\sqrt{d}} + b_j,\ 0\Bigr),$$

in the [[NTK parameterization]], with every $w_j$ and $a_j$ standard normal at the start and the biases at zero. Train it by [[Stochastic gradient descent (definition)|stochastic gradient descent]] on the [[Squared loss|squared loss]]. Train two such networks from different seeds, with different orders of minibatches, and measure the [[Loss barrier along a linear path|loss barrier]] on the straight line between their parameters, on a test set.

As trained, the two networks are separated by a barrier of about $0.25$ at every width from $4$ to $256$: $0.27$ at width $256$, ten times the test loss of the networks themselves. Reorder the hidden units of the second network to match those of the first, which is a [[Permutation symmetry of a neural network|permutation symmetry]] and does not change what it computes. The barrier then depends on the width. At width $4$, the target's own width, it stays at $0.12$. At width $16$ it is $0.010$, and at width $256$ it is $0.0026$, a hundredth of the barrier before matching. These are means over four pairs.

> [!notation]
> - $a_j$ — the weight of the output on hidden unit $j$.
> - $c$ — the bias of the output.

## Method

The experiment is `linear-mode-connectivity-modulo-permutation`. Its findings, with the bounds that this note states, are at width $256$:

- the barrier without matching, at least $0.15$;
- the barrier after matching, at most $0.005$, and at most $5\%$ of the barrier without;
- the test loss of the trained networks, at most $0.05$.

Across widths, the barrier after matching at width $256$ is at most half of that at width $16$, and at width $4$ it is at least $0.05$.

- **Data.** The target's weight vectors are drawn uniformly on the unit sphere. The $1000$ training and $2000$ test points are drawn once (seed $7$).
- **Training.** Each network has its own starting seed and its own order of minibatches. It is trained with learning rate $0.2$ and minibatches of $32$, drawn without replacement, for $40$ passes over the training set. Four pairs are trained at each of the widths $4$, $16$, $64$ and $256$.
- **The barrier.** It is the largest excess of the test loss (half the mean squared error) over the straight line between the test losses of the two ends, over $21$ evenly spaced points of the line between the two parameter vectors. This is the barrier of [[entezari2022role]] (Equation 1), evaluated on a grid.
- **The matching.** The hidden units of the second network are reordered by the permutation that maximizes the sum, over matched pairs of units, of the inner products of their incoming weights, biases and outgoing weights. It is found exactly by the Hungarian algorithm. Each number is the mean over the four pairs.

## Remarks

- The barrier without matching does not fall with the width, while the barrier after matching does. That is the direction [[Most SGD solutions are linearly mode connected modulo permutation]] predicts: above a width, a permutation makes the barrier between the solutions SGD reaches nearly zero, and here the width is the quantity that varies. The conjecture is a statement about the barrier after a permutation, not about basins; this experiment never measures or defines one.
- In the parametrization of the neural tangent kernel the weights of a wide network move little in training, and [[Wide one-hidden-layer ReLU networks are linearly mode connected at initialization modulo permutation]] proves that wide networks are connected modulo permutation at their random start. The small barrier at width $256$ may owe much to that. A parametrization in which the hidden units move far from their start would test the conjecture further: [[Two wide two-layer networks trained by SGD in the mean-field regime are linearly mode connected modulo permutation]] proves it in such a regime, for a bounded activation and one pass of SGD.
- The matching uses the weights only. The least barrier over all permutations is at most the barrier after this matching, so the numbers here bound it from above. The source searches permutations by simulated annealing (Section 4.2), but its objective is not the barrier this note measures: SA1 minimises the average pairwise barrier over candidate permutations and SA2 the train error of the averaged permuted models.
- At width $256$ the barrier after matching, $0.0026$, is a tenth of the test loss $0.025$; both numbers are this note's experiment's. Whether it counts as near zero depends on the loss it is compared with.
- On the width-dependence of the barrier after weight matching, in this note's experiment `linear-mode-connectivity-modulo-permutation`: the barrier after the matched units falls from $0.12$ at width $4$ to $0.0026$ at width $256$ while the unmatched barrier stays at about $0.25$, and since the matching is one permutation the numbers bound the barrier of the best alignment from above — the experiment's own inference, not a statement of [[entezari2022role]], which reports no best-aligned barrier at any width — so on this task and architecture the best-aligned barrier is measured to be small at width $256$ and positive at width $4$. This is an MLP, not the residual network the open problem [[Limits of permutation alignment]] asks about, and weight matching is one permutation, not the best one, so the numbers bound the best barrier from above rather than measure it.
