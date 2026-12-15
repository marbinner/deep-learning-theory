---
type: result
summary: "For a two-layer ReLU network with a trained output head on the squared error, mild overparameterization leaves all but an epsilon fraction of activation regions without bad local minima, for almost all datasets."
rigor: proved
kind: theorem
provenance: published
source: "[[karhadkar2024mildly]]"
locator: "Theorem 5"
assumes: ["[[Two-layer ReLU network with an unnormalized readout]]", "[[Squared loss]]", "[[Generic finite dataset]]", "[[Mild overparameterization of the width in a two-layer ReLU network]]"]
independent-of: [target, initialization, algorithm]
models: ["[[Two-layer network]]"]
review: draft
---

Let $n$ be the number of points of the training set $(X, y)$, $X \in \mathbb{R}^{d_0 \times n}$, let the model be a [[Two-layer ReLU network with an unnormalized readout|two-layer ReLU network with an unnormalized readout]] of $d_1$ hidden units, whose output weights $v \in \mathbb{R}^{d_1}$ are part of the model, and let $L$ be the [[Squared loss|squared error]]. Let $\varepsilon > 0$ and suppose

$$d_1 \ge \max\left(\frac{n}{d_0}, \Omega\left(\log\left(\frac{n}{\varepsilon d_0}\right)\right)\right).$$

Then, for generic datasets $(X, y)$, in all but at most $\lceil \varepsilon 2^{nd_1} \rceil$ activation regions of the parameter space — an $\varepsilon$ fraction of all regions — every differentiable critical point of $L$ with nonzero entries for $v$ is a global minimum. The source proves that the Jacobian of the parameterization map has full rank on most activation patterns, by random-matrix results on binary matrices, and that a full-rank Jacobian rules out bad local minima in the region.

```quote
Theorem 5. Let $\epsilon>0$. If $d_{1}\geq\max\left(\frac{n}{d_{0}},\Omega\left(\log\left(\frac{n}{\epsilon d_{0}}\right)\right)\right)$, then for generic datasets $(X,y)$, the following holds. In all but at most $\lceil\epsilon 2^{nd_{1}}\rceil$ activation regions (i.e., an $\epsilon$ fraction of all regions), every differentiable critical point of $L$ with nonzero entries for $v$ is a global minimum.
```

> [!notation]
> - $\varepsilon$ — the fraction of activation regions that the statement bounds, as the source writes it; a parameter of the statement and not of the network.
> - $v$ — the readout of the network, a vector of $d_1$ weights; the source's Lemma 4 shows that the rank of the Jacobian of the parameterization does not depend on its values, as long as every entry is nonzero.

## Proof

In the source, Theorem 5 and its proof in Appendix A. The method is to show that the Jacobian of the parameterization map over the dataset has full rank on most activation patterns, using results from random matrix theory on binary matrices, and that on a region of full-rank Jacobian every differentiable critical point of the loss with nonzero readout entries is a global minimum (Liu 2021, as the source cites it).

## Remarks

- The source writes the fraction as `ϵ`, the number of training points as `n`, the input dimension as `d0` and the hidden width as `d1`; this note keeps those symbols, because they are the source's and the wiki's registry has no symbol for the fraction of activation regions.
- "Generic" is a property of the dataset, not of the loss surface: the conclusion holds for all datasets $(X, y)$ outside a proper algebraic subset of dataset space, a set of full Lebesgue measure. The source says explicitly that, unlike Safran & Shamir (2018), it does not assume any particular distribution on its datasets, and its results hold for almost all datasets (Section 1.2).
- The conclusion holds on all but an $\varepsilon$ fraction of activation regions of the parameter space, whether or not a region is non-empty; on the regions that the source does not exclude, the loss can still have bad local minima, and the source's experiments find a phase transition from full-rank to rank-deficient Jacobians as overparameterization varies.
- The source extends the result to one-dimensional input data with biases (Theorem 10) and to deeper networks (Theorem 14); Theorem 10's statement is that, for distinct data points and $d_1 \ge 2n \log(n/\varepsilon)$, all but at most an $\varepsilon$ fraction of non-empty activation regions have a full-rank Jacobian and every differentiable critical point with nonzero readout entries is a global minimum.