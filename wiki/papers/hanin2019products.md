---
type: paper
title: "Products of Many Large Random Matrices and Gradients in Deep Neural Networks"
authors: [Boris Hanin, Mihai Nica]
year: 2020
venue: "Communications in Mathematical Physics 376, 287-322"
arxiv: "1812.05994"
doi: "10.1007/s00220-019-03624-z"
summary: Shows that the log-norm of a product of many large random matrices is asymptotically Gaussian in the joint limit where the number of factors and the widths tend to infinity together, and applies this to deep ReLU network Jacobians.
review: draft
---

> [!notation]
> - $M^{(d)}$ — the product of $d$ independent rectangular random matrices of the paper's model, of sizes $n_d \times n_{d-1}$ down to $n_1 \times n_0$, acting on a fixed unit vector $u$.
> - $D^{(i)}$ — the diagonal matrix of the $i$-th factor of the product, with i.i.d. Bernoulli($p$) entries; for the ReLU application $p = \frac{1}{2}$.
> - $\beta$ — the variance parameter of the Gaussian that the log-norm $\log\bigl(\frac{n_0}{n_d} \lVert M^{(d)} u \rVert_2^2\bigr)$ approaches in the joint limit (Theorem 1); the quantity whose fluctuations it measures.
> - $\mu_4$ — the fourth moment of the entry distribution of the factors, three for a Gaussian entry.
> - $\mu$ — the distribution of the i.i.d. entries of the factors, with all moments finite.
> - $u$ — the fixed unit vector on which the product acts.
> - $\mathrm{Jac}^{(d)}$ — the input-output Jacobian of the ReLU network of the application; $\mathrm{Jac}^{(j \to j')}$ is the layer-to-layer Jacobian from layer $j$ to layer $j'$.

## What it shows

- The model is a product $M^{(d)} = X^{(d)} \cdots X^{(1)}$ of $d$ independent rectangular random matrices $X^{(i)} = (p\, n_{i-1})^{-1/2} D^{(i)} W^{(i)}$, where $W^{(i)}$ has i.i.d. entries from a distribution $\mu$ satisfying the paper's four conditions (i)-(iv): centred with unit variance, symmetric around 0, all moments finite, no atoms, and $D^{(i)}$ is a diagonal Bernoulli($p$) matrix, acting on a fixed unit vector $u$ (Eq. (2)). The number of factors $d$ is the depth of the network in the application.
- Theorem 1: in the joint limit $d \to \infty$ with the widths tending to infinity under the regime $0 < \limsup_{d\to\infty}\sum_{j=1}^{d} 1/n_j(d) < \infty$ (Eq. (8); the paper keeps $n_0$ fixed), the squared norm $\frac{n_0}{n_d} \lVert M^{(d)} u \rVert_2^2$ is approximately log-normal with variance parameter $\beta = (\frac{3}{p} - 1) \sum_{i=1}^d \frac{1}{n_i} + \frac{\mu_4 - 3}{p\, n_1} \lVert u \rVert_4^4$; the Kolmogorov-Smirnov distance to the Gaussian $\mathcal{N}(-\frac{1}{2}\beta, \beta)$ is bounded by $O(\sum_{i=1}^d n_i^{-2})^{1/5}$ and every moment converges to the log-normal moment.
- Proposition 2: for a deep ReLU network of depth $d$ with layer widths $n_0, \dots, n_d$ and weights drawn i.i.d. from $\mu$, the layer-to-layer Jacobian $\mathrm{Jac}^{(j \to j')}$ times a diagonal sign matrix has the same law as the product $D^{(j')} W^{(j')} \cdots D^{(j)} W^{(j)}$ of Bernoulli($\frac{1}{2}$) diagonal matrices times independent matrices, which is the model of Theorem 1 with $p = \frac{1}{2}$.
- Corollary 3: for a fully connected depth-$d$ ReLU network with weights of variance $2/n_i$ and biases drawn from a measure with the same assumptions, the centred log-norm $\beta^{-1/2}(\log(\frac{n_d}{n_0} \lVert \mathrm{Jac}^{(d)} u \rVert^2) + \frac{\beta}{2})$ is asymptotically standard Gaussian, with variance $\beta = 5 \sum_{i=1}^d \frac{1}{n_i} + \frac{2(\mu_4 - 3)}{n_1} \lVert u \rVert_4^4$, up to an error $O(\sum_{i=1}^d n_i^{-2})$ in the Kolmogorov-Smirnov distance; under the paper's regime $\sum_i 1/n_i$ is bounded, so $\beta$ stays bounded, and for Gaussian entries the fourth-moment term vanishes, leaving $\beta = 5 \sum_i 1/n_i$.

## Limits

- The Gaussian limit is joint in $d$ and the $n_i$: it holds under the regime $0 < \limsup_{d\to\infty}\sum_i 1/n_i(d) < \infty$ with $n_0$ fixed, not at fixed depth with infinite width, and the two limits do not commute (Section 1.1).
- The entries are required to be i.i.d. with all moments finite; the variance formula involves the fourth moment $\mu_4$, and the Gaussian case is singled out only through $\mu_4 = 3$.
- The application to ReLU networks is at initialization, with i.i.d. weights of a fixed variance per layer, and the Bernoulli diagonal matrices come from the activation pattern of the forward pass at the given input, not from training dynamics.