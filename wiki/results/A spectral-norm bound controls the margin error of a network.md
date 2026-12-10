---
type: result
summary: For a feedforward network with fixed nonlinearities, the classification error is bounded by the empirical margin risk plus a term that scales with the product of the spectral norms of the weight matrices over the margin.
rigor: proved
kind: theorem
provenance: published
source: "[[bartlett2017spectrally]]"
locator: "Theorem 1.1"
assumes: []
independent-of: [data, target, initialization, regime]
architectures: ["[[Multilayer perceptron]]"]
quantity: ["[[Rademacher complexity (definition)]]"]
about: ["[[Rademacher complexity]]"]
review: draft
---

Let the nonlinearities of a feedforward network be fixed, each being Lipschitz with a constant $\rho_i$ and vanishing at zero, and let reference matrices of the same dimensions as the weight matrices be given. Then for examples drawn independently from any distribution over inputs and labels, with probability at least $1 - \delta$ over the sample, every margin $\gamma > 0$ and every network with a given set of weight matrices satisfy the bound of the source, whose leading term scales with the spectral complexity of the weight matrices, the product of their spectral norms times a correction factor that sums, over the layers, the $(2,1)$-norms of the differences of the transposed weight matrices from the reference matrices, over the margin. The empirical margin risk of the network and the norm of the data matrix are the other quantities in the bound. The bound is stated for the classification error, so the objective is the 0--1 loss through the margin, and it says nothing about the algorithm that finds the weights.

```quote
Let nonlinearities $(\sigma_{1},\ldots,\sigma_{L})$ and reference matrices $(M_{1},\ldots,M_{L})$ be given as above (i.e., $\sigma_{i}$ is $\rho_{i}$-Lipschitz and $\sigma_{i}(0)=0$). Then for $(x,y),(x_{1},y_{1}),\ldots,(x_{n},y_{n})$ drawn iid from any probability distribution over $\mathbb{R}^{d}\times\{1,\ldots,k\}$, with probability at least $1-\delta$ over $((x_{i},y_{i}))_{i=1}^{n}$, every margin $\gamma>0$ and network [...] with weight matrices $\mathcal{A}=(A_{1},\ldots,A_{L})$ satisfy [...] where $\widehat{\mathcal{R}}_{\gamma}(f)\leq n^{-1}\sum_{i}\mathds{1}\mathinner{\left[f(x_{i})_{y_{i}}\leq\gamma+\max_{j\neq y_{i}}f(x_{i})_{j}\right]}$ and $\|X\|_{2}=\sqrt{\sum_{i}\|x_{i}\|_{2}^{2}}$. The full proof and a generalization beyond spectral norms is relegated to the appendix.
```

> [!notation]
> - $\rho_i$ — the Lipschitz constant of the nonlinearity of layer $i$; the source writes it `$\rho_i$`, which this wiki reserves for a momentum parameter.
> - $\gamma$ — the margin: the gap between the output for the correct label and the largest other output.
> - $\delta$ — the probability with which the bound may fail.
> - $\widehat{\mathcal{R}}_\gamma$ — the empirical margin risk of the network on the sample; the source writes it `$\widehat{\mathcal{R}}_{\gamma}$`.

## Proof

In the source, Theorem 1.1 is proved in the appendix by a layer-wise induction that bounds the covering numbers of the network class in terms of the spectral norms of the weight matrices, and then applies a Dudley entropy integral bound on the empirical Rademacher complexity of the margin-loss class; the sketch is in Section 3 of the paper.

## Remarks

- The bound is stated for every network whose weight matrices are given, not for a particular training algorithm; the empirical study of the paper trains networks with SGD and observes that the bound moves with the excess risk.
- The correction factor beyond the product of spectral norms is specific to the proof; the paper notes that the bound can be adapted to other operator norms at each layer.
- Prior work handles the multiclass problem via a Rademacher analysis on each coordinate of a $k$-tuple of functions and pays a factor of $\sqrt{k}$ in the number of classes; the covering-number route avoids an explicit dependence on $k$, and whether the bound can be proved by Rademacher complexity alone is left open by the paper.
- The source states the bound with the probability of a misclassification on the left, the empirical margin risk $\widehat{\mathcal{R}}_\gamma$ on the right, and the spectral complexity $R$ of the weight matrices in the leading term; the notation block of this note keeps only the symbols the wiki does not reserve.
- The source states the bound for the classification error through the margin and not for one trained by an algorithm; the objective and the algorithm are left out, a gap in the note and no claim.