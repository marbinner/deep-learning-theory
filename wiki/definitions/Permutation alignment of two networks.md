---
type: definition
kind: procedure
summary: The choice of a permutation of the hidden units of one trained network that makes it closest to another, by matching their activations or their weights, before the two are averaged.
axis: algorithm
source: "[[ainsworth2023git]]"
locator: "Sections 3.1 and 3.2"
review: draft
---

Let $\theta$ and $\theta'$ be the parameters of two networks of the same architecture, and let $\varpi$ be a [[Permutation symmetry of a neural network|permutation symmetry]]. A **permutation alignment of the two networks** is a choice of $\varpi$ that makes $\varpi(\theta')$ close to $\theta$, so that the two parameter vectors can be averaged. Two rules choose it.

- **Activation matching** chooses each $P^{(l)}$ separately, to minimize the squared distance between the activations of the two networks on a set of inputs:
$$\sum_{i=1}^{n} \bigl\lVert Z_i^{(l)} - P^{(l)} Z_i'^{(l)} \bigr\rVert^2,$$
over $P^{(l)} \in \Pi_{m_l}$, where $Z_i^{(l)}$ is the activation of layer $l$ on input $i$. This is a linear assignment problem.
- **Weight matching** chooses the whole tuple $\varpi$ at once, to maximize $\operatorname{vec}(\theta)^\top \operatorname{vec}(\varpi(\theta'))$, the inner product of the two parameter vectors after the permutation. This is a sum of bilinear assignment problems, which is NP-hard for more than two layers; it is solved layer by layer by coordinate descent.

```quote
Following the classic Hebbian mantra, “[neural network units] that fire together, wire together” (Hebb, 2005), we consider associating units across two models by performing regression between their activations. Matching activations between models is compelling since it captures the intuitive notion that two models must learn similar features to accomplish the same task (Li et al., 2016). Provided activations for each model, we aim to associate each unit in $A$ with a unit in $B$. It stands to reason that a linear relationship may exist between the activations of the two models. We fit this into the regression framework by constraining ordinary least squares (OLS) to solutions in the set of permutation matrices, $S_{d}$. For activations of the $\ell$'th layer, let ${\bm{Z}}^{(A)},{\bm{Z}}^{(B)}\in\mathbb{R}^{d\times n}$ denote the $d$-dim. activations for all $n$ training data points in models $A$ and $B$, respectively. Then, $$\displaystyle{\bm{P}}_{\ell}\,=\,\argmin_{{\bm{P}}\in S_{d}}\;\sum_{i=1}^{n}\|{\bm{Z}}_{:,i}^{(A)}-{\bm{P}}{\bm{Z}}_{:,i}^{(B)}\|^{2}\,=\,\argmax_{{\bm{P}}\in S_{d}}\;\langle{\bm{P}},{\bm{Z}}^{(A)}({\bm{Z}}^{(B)})^{\top}\rangle_{F},$$ where $\langle{\bm{A}},{\bm{B}}\rangle_{F}=\sum_{i,j}A_{i,j}B_{i,j}$ denotes the Frobenius inner product between real-valued matrices ${\bm{A}}$ and ${\bm{B}}$. Conveniently, eq. 1 constitutes a “linear assignment problem” (LAP) (Bertsekas, 1998) for which efficient, practical algorithms are known.
```

> [!notation]
> - $Z^{(l)}$ — the matrix whose column $i$ is the activation of layer $l$ on input $i$.
> - $\Pi_m$ — the set of $m \times m$ permutation matrices.
> - $\operatorname{vec}$ — the operator that stacks the entries of the parameters into one column.

## Remarks

- The source writes the two models as `A` and `B` and their parameters as `Θ_A` and `Θ_B`; this note writes the parameters as $\theta$ and $\theta'$, because $\Theta$ is the neural tangent kernel in the wiki's notation.
- Activation matching uses the data and is separable over layers. Weight matching uses no data and solves all layers together; [[ainsworth2023git]] reports that the two perform similarly, that weight matching is orders of magnitude faster, and that it is the method of choice when the data cannot be shared (Section 5.1).
- A third rule learns the permutation through a straight-through estimator, initializing from the weight-matching solution and optimizing the loss at the midpoint of the interpolation; it is the most expensive of the three (Section 3.3).
- The aligned networks are then averaged, $\theta_{\mathrm{merged}} = \tfrac{1}{2}\bigl(\theta + \varpi(\theta')\bigr)$, which is the merging step that [[Model soup (definition)|model soups]] and [[Task arithmetic and model merging]] perform without the alignment.
- [[tatro2020optimizing]] chooses the permutation by correlation of post-activations, which is the same assignment problem with a different cost, and [[singh2020model]] relaxes the permutation to a soft transport plan.
