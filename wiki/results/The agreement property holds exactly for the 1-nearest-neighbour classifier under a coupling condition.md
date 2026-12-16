---
type: result
summary: Under a coupling condition on the distribution and the nearest-neighbour rule, the test accuracy of the 1-nearest-neighbour classifier equals its agreement with a 1-NN trained on an independent train set.
rigor: proved
kind: theorem
provenance: published
source: "[[nakkiran2020distributional]]"
locator: "Theorem 2, Appendix G.2"
assumes: ["[[Two independent runs of one stochastic training algorithm]]"]
independent-of: [target, architecture, initialization, objective, algorithm, regime]
about: ["[[Deep ensembles]]"]
review: draft
---

Let $\mathcal{D}$ be a distribution on inputs and labels and $n$ the number of train samples. Suppose the 1-nearest-neighbour rule satisfies the following regularity condition: if two independent train sets $S_1, S_2$ of $n$ samples are drawn from $\mathcal{D}$, then the coupling that takes a random training input with its nearest neighbour in the other train set is statistically close (within $\delta$) to the coupling that takes the nearest neighbours in $S_1$ and in $S_2$ of a random test input. Then the test accuracy of the 1-NN classifier trained on one train set is close to its agreement with the 1-NN classifier trained on an independent train set,

$$\mathbb{P}\bigl[\mathrm{NN}^{(y)}_{S}(x) = y\bigr] \approx_\delta \mathbb{P}\bigl[\mathrm{NN}^{(y)}_{S_1}(x) = \mathrm{NN}^{(y)}_{S_2}(x)\bigr] ,$$

with $S \sim \mathcal{D}^n$ and $(x, y) \sim \mathcal{D}$: the Agreement Property holds exactly for the 1-nearest-neighbour classifier under this condition.

```quote
#### Theorem 2 (Agreement Property) .

For a given distribution $\mathcal{D}$ on $(x,y)$, and given number of train samples $n\in\mathbb{N}$, suppose $\mathrm{NN}$ satisfies the following regularity condition: If we sample two independent train sets $S_{1},S_{2}$, then the following two “couplings” are statistically close: [...] The LHS is simply a random test point $x_{i}$, along with its nearest-neighbor in the train set. The RHS produces an $(x_{i},x_{j})$ by sampling two independent train sets, sampling a test point $x\sim D$, and producing the nearest-neighbor of $x$ in $S_{1}$ and $S_{2}$ respectively.

Then:

$\displaystyle\Pr_{\begin{subarray}{c}S\sim\mathcal{D}^{n}\\
(x,y)\sim\mathcal{D}\end{subarray}}[\mathrm{NN}^{(y)}_{S}(x)=y]\approx_{\delta}\Pr_{\begin{subarray}{c}S_{1}\sim\mathcal{D}^{n}\\
S_{2}\sim\mathcal{D}^{n}\\
(x,y)\sim\mathcal{D}\end{subarray}}[\mathrm{NN}^{(y)}_{S_{1}}(x)=\mathrm{NN}^{(y)}_{S_{2}}(x)]$
```

> [!notation]
> - $\mathrm{NN}_{S}(x)$ — the nearest neighbour of the input $x$ among the points of the train set $S$; $\mathrm{NN}^{(y)}_{S}(x)$ is its label when $x$ is the nearest neighbour in $S$ of a point of label $y$.
> - $\approx_\delta$ — statistically close within $\delta$: the two distributions of the coupling differ by at most $\delta$ in total variation, as the source writes it.
> - $P$ — the coupling of a random training input with its nearest neighbour in the other train set.
> - $Q$ — the coupling of the two nearest neighbours in the two train sets of a random test input.

## Proof

The source proves it in Appendix G.2: it samples the train sets in the order of the inputs first and the labels last, writes the test accuracy as an expectation over the coupling $P$ — a random training input with its nearest neighbour in the other train set — and the agreement as the same expectation over the coupling $Q$ — the two nearest neighbours of a random test input; the regularity condition says $P$ and $Q$ are close, and the two probabilities differ by at most $\delta$.

## Remarks

- The theorem is the one proved case of the Agreement Property; the property itself is a conjecture for the classifier families the source measures ([[The agreement property holds for interpolating classifiers]]).
- The condition is a coupling condition on the distribution and the nearest-neighbour rule, not a property of neural networks; the source views the theorem as evidence that the classifiers it studies have local properties similar to 1-nearest-neighbours (its Section 4.5).
- The source's Theorem 1, for the Feature Calibration Property (Conjecture 1), does not extend to $k$-nearest-neighbour classifiers, which take a plurality vote of neighbouring train points, while a randomized version that picks one of the neighbouring train points at random does satisfy it (its Section 4.5); the paper states nothing of the kind for the Agreement Property, which is Theorem 2's subject.