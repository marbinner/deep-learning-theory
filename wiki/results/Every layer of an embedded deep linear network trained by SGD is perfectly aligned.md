---
type: result
summary: Two embedded deep linear networks of any widths, depths and initializations, trained by stochastic gradient descent on two invertible views of one dataset with a linear target plus noise, have every pair of layers perfectly aligned.
rigor: proved
kind: theorem
provenance: published
source: "[[ziyin2025proof]]"
locator: "Theorem 1"
assumes: ["[[Embedded deep linear network]]", "[[One dataset seen through two invertible transforms]]", "[[Linear model with additive noise]]", "[[Stochastic gradient descent at a small learning rate selects the minimum expected squared gradient norm]]"]
independent-of: [initialization]
uses: ["[[Perfect layer alignment]]"]
models: ["[[Deep linear network]]"]
supports: ["[[The platonic representation hypothesis (conjecture)]]"]
review: draft
---

Two [[Embedded deep linear network|embedded deep linear networks]] of any widths no smaller than the rank of the target map, any depths and any initializations, trained by [[Stochastic gradient descent (definition)|stochastic gradient descent]] at a small learning rate on two [[One dataset seen through two invertible transforms|invertible views]] of one dataset whose labels follow a [[Linear model with additive noise|linear model with additive noise]] — a linear map of the input plus noise that is independent of the input and has full-rank covariance — and at any global minimum of the entropic loss, the training loss plus the expected squared gradient norm, have every pair of layers [[Perfect layer alignment|perfectly aligned]]: within one network or across the two, the inner products between pairs of inputs agree up to one constant. By Equation 13 of the source these minima are the global minima of the training loss that also minimize the expected squared gradient norm, the solution that stochastic gradient descent selects.

```quote
We train $f_{A}$ on $\mathcal{D}_{Z_{A}}$ and $f_{B}$ on $\mathcal{D}_{Z_{B}}$. Let the width of $A$ and $B$ be no smaller than the rank of $V^{*}$. Let both networks be at any global minimum of Eq. (12). Then, for any invertible $M^{O}_{A},M^{I}_{A},Z_{A},M^{O}_{B},M^{I}_{B},Z_{B}$, for any possible pair of $i$ and $j$, [...] $h^{i}_{A}$ and $h^{j}_{A}$ are perfectly aligned; [...] $h^{i}_{B}$ and $h^{j}_{B}$ are perfectly aligned; [...] $h^{i}_{A}$ and $h^{j}_{B}$ are perfectly aligned.
```

> [!notation]
> - $V^{\star}$ — the target matrix of the linear model: the labels are the product of $V^{\star}$ with the input plus noise.

## Proof

The proof in the source has two steps. First, every global minimum of the training loss has the product of the trainable weight matrices equal to a fixed matrix, so the input-output map is the same for both networks whatever the initialization, as long as the width is no smaller than the rank of the target map. Second, the global minima form a manifold on which the loss is unchanged by a symmetry of the product of two adjacent layers, and the source shows that among these minima the one that minimizes the expected squared gradient norm — the quantity that stochastic gradient descent selects, the "entropy" of the source — makes every pair of layers satisfy the alignment equations. The theorem is stated at the global minima of the entropic loss (Equation 12), which by Equation 13 are the global minima of the training loss that also minimize the expected squared gradient norm. The alignment equations are independent of the frozen matrices and of the view matrices, which is why the alignment holds across the two networks. Most of the global minima are not aligned, so the result is about what the algorithm selects, not about the loss alone.

## Remarks

- The statement is for the idealized model of [[ziyin2025proof]]: linear layers, a linear target plus noise with full-rank covariance, the squared loss, and stochastic gradient descent at a small learning rate. The source notes that the residual of the prediction must be independent of the input for the proof to go through, and that generic labels break the alignment (Section 2).
- Gradient flow does not reach perfect alignment: it conserves the quantities $W_{i+1}^{\top}W_{i+1}-W_{i}W_{i}^{\top}$, so it converges to solutions that are strongly initialization-dependent, and two networks with different initializations do not share aligned representations (Section 5, "Gradient Flow Breaks PRH"). Separately, the source notes that the limit of infinite training time and the limit of vanishing learning rate do not commute in its setting — the time-then-learning-rate limit ignores the entropic effect the other takes into account — but states this for the kernel-regression solution, not for gradient flow (Section 6, Equation 72).
- The source suggests at least six ways the perfect alignment breaks: weight decay, gradient flow, transformations of the label, convergence to a saddle or local minimum, data heterogeneity beyond the shared view, and the edge of stability preventing stochastic gradient descent from reaching very sharp aligned solutions (Section 5).
- The source writes the layer as `h^{i}_{A}` and labels the two networks with subscripts `A` and `B`; its theorem has three parts, aligning the layers of each network within itself and the layers of the two networks across them.
- The source reads part (3) of its theorem, the alignment across the two networks, as the perfect platonic representation hypothesis, and parts (1) and (2) as following from it (Section 2).