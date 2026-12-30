---
type: result
aliases: ["The agreement property holds exactly for the 1-nearest-neighbour classifier under a coupling condition"]
summary: The difference between test accuracy and agreement of two independently trained 1-nearest-neighbour classifiers is bounded by the total variation distance between two distributions on pairs of inputs.
rigor: proved
kind: theorem
provenance: published
source: "[[nakkiran2020distributional]]"
locator: "Theorem 2, Appendix G.2"
assumes: ["[[Two independent runs of one stochastic training algorithm]]", "[[Close nearest-neighbour couplings]]"]
independent-of: [target, architecture, initialization, objective, regime]
about: ["[[Deep ensembles]]"]
review: draft
---

Draw two independent training sets $S_1$ and $S_2$ of $n$ examples each from $\mathcal{D}$. Suppose [[Close nearest-neighbour couplings|the two nearest-neighbour couplings]] are within $\delta$ in total variation. Then the test accuracy of a 1-nearest-neighbour classifier and the probability that the two classifiers agree on a fresh test input differ by at most $\delta$,

$$\mathbb{P}\bigl[\mathrm{NN}^{(y)}_{S}(x) = y\bigr] \approx_\delta \mathbb{P}\bigl[\mathrm{NN}^{(y)}_{S_1}(x) = \mathrm{NN}^{(y)}_{S_2}(x)\bigr] ,$$

where $S \sim \mathcal{D}^n$ and $(x, y) \sim \mathcal{D}$ is an independent test example. The probabilities average over the training sets and the test example.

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
> - $\mathrm{NN}^{(y)}_{S}(x)$ — the label of the nearest neighbour of $x$ in $S$.
> - $\approx_\delta$ — the absolute difference between the two probabilities is at most $\delta$.

## Proof

In Appendix G.2 the authors draw the inputs first and their labels last. Conditional on two inputs, the probability that their labels agree is a number between zero and one. Its expectation under $P$ is the test accuracy. Its expectation under $Q$ is the agreement of the two classifiers. The difference between the expectations is therefore at most the total variation distance between $P$ and $Q$.

## Remarks

- The theorem is the one proved case of the Agreement Property; the property itself is a conjecture for the classifier families the source measures ([[The agreement property holds for interpolating classifiers]]).
- The condition is a coupling condition on the distribution and the nearest-neighbour rule, not a property of neural networks; the source views the theorem as evidence that the classifiers it studies have local properties similar to 1-nearest-neighbours (its Section 4.5).
- The source's Theorem 1, for the Feature Calibration Property (Conjecture 1), does not extend to $k$-nearest-neighbour classifiers, which take a plurality vote of neighbouring train points, while a randomized version that picks one of the neighbouring train points at random does satisfy it (its Section 4.5); the paper states nothing of the kind for the Agreement Property, which is Theorem 2's subject.