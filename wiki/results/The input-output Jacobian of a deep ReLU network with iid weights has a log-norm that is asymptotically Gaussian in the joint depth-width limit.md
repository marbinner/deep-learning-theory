---
type: result
summary: The input-output Jacobian of a deep ReLU network with i.i.d. weights has a log-norm that is asymptotically Gaussian in the joint depth-width limit, with an explicit variance that stays bounded in the paper's regime.
rigor: proved
kind: theorem
provenance: published
source: "[[hanin2019products]]"
locator: "Corollary 3, with Proposition 2"
assumes: ["[[Joint scaling limit of the number of factors and the widths]]"]
independent-of: [data, target, objective, algorithm]
uses: ["[[Input-output Jacobian]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Vanishing and exploding gradients]]", "[[Free probability and random matrices]]"]
review: draft
---

> [!notation]
> - $\mathrm{Jac}^{(d)}$ — the input-output Jacobian of the ReLU network of the source's application.
> - $\beta$ — the asymptotic variance of the centred log-norm in the joint limit.
> - $\mu_4$ — the fourth moment of the entry distribution of the weights, three for a Gaussian entry.
> - $\mu$ — the distribution of the i.i.d. entries of the weights, centred and of unit variance, with all moments finite.
> - $u$ — the fixed unit vector on which the Jacobian acts.

Let a fully connected depth-$d$ [[Multilayer perceptron]] with the ReLU activation have layer widths $n_0, \dots, n_d$, with the weights drawn i.i.d. from a distribution $\mu$ of centred, unit-variance, symmetric entries with all moments finite and no atoms (the source's conditions (i)–(iv)), scaled to have variance $2/n_i$ (the source's $2/\text{fan-in}$), and with biases drawn i.i.d. from any measure satisfying the same assumptions. Fix a unit vector $u$ and write $\mathrm{Jac}^{(d)}$ for the [[Input-output Jacobian|input-output Jacobian]] of the network at initialization. In the joint limit in which the depth and every width tend to infinity together, with $0 < \limsup_{d\to\infty}\sum_{i=1}^{d} 1/n_i < \infty$ (the paper's regime (8), and $n_0$ fixed — the paper "specifically do[es] not take $n_{0}$ to infinity"; [[Joint scaling limit of the number of factors and the widths]]), the centred log-norm

$$\beta^{-1/2}\left(\log\left(\frac{n_d}{n_0} \lVert \mathrm{Jac}^{(d)} u \rVert^2\right) + \frac{\beta}{2}\right)$$

converges in distribution to the standard Gaussian, with

$$\beta = 5 \sum_{i=1}^{d} \frac{1}{n_i} + \frac{2(\mu_4 - 3)}{n_1} \lVert u \rVert_4^4 ,$$

and the error in the Kolmogorov–Smirnov distance is $O\bigl(\sum_{i=1}^{d} n_i^{-2}\bigr)$, with the implicit constant uniform when $\beta$ ranges over a compact subset of $(0,\infty)$; under the paper's regime $\sum_i 1/n_i$ is bounded, so $\beta$ stays bounded — for Gaussian entries $\mu_4 = 3$ and the fourth-moment term vanishes, leaving $\beta = 5 \sum_i 1/n_i$, and with all widths equal and proportional to $d$ the variance is of order one.

```quote
Corollary 3. Let $\mathcal{N}$ be a fully connected depth $d$ $\Relu$ net with hidden layer width $n_{0},\ldots,n_{d}$ and randomly initialized weights drawn i.i.d. from the measure $\mu$ and scaled to have variance $2/\text{fan-in}=2/n_{i}$ as in (2). [...] Fix any $\vec{u}\in{\mathbb{R}}^{n_{0}}$ with $\left\|\vec{u}\right\|=1$ and write ${\mathop{\mathrm{Jac}}}^{(d)}$ for the input-output Jacobian of $\mathcal{N}$. [...] $\beta\penalty\ \stackrel{{\scriptstyle\Delta}}{{=}}\penalty\ 5\sum_{i=1}^{d}\frac{1}{n_{i}}+\frac{2(\mu_{4}-3)}{n_{1}}\left\|\vec{u}\right\|_{4}^{4}$ and the implicit constant is uniform when $\beta$ ranges over a compact subset of $(0,\infty)$.
```

## Proof

The source derives it from its Theorem 1 (the log-norm of a product of many large random matrices) through Proposition 2: the layer-to-layer Jacobian of a ReLU network times a diagonal $\pm 1$ matrix has the same law as a product of Bernoulli($\frac{1}{2}$) diagonal matrices times independent matrices with i.i.d. entries from $\mu$, which is the model of Theorem 1 with $p = \frac{1}{2}$; the variance $\beta$ of Corollary 3 follows from that of Theorem 1 with this $p$.

## Remarks

- The statement is about the network at initialization, with i.i.d. weights; the Bernoulli diagonal matrices come from the activation pattern of the forward pass at the given input, not from training.
- The Gaussian limit is joint in the depth and the widths: it holds when both tend to infinity with $\sum 1/n_i$ bounded. The source's Section 1.1 shows the two iterated limits differ for the matrix product itself, in the case $p=1$ with Gaussian entries; it proves no iterated limit for the Jacobian, so this statement does not claim what happens at fixed depth with the widths growing.
- The result gives the distribution of the log-norm of the Jacobian applied to one fixed direction; the [[A Gaussian initialization leaves the input-output Jacobian of a deep ReLU network ill-conditioned at depth|ill-conditioning result]] of [[pennington2017resurrecting]] concerns a different quantity of the same Jacobian, the extreme singular values at critical initialization. The source does not compare the two results.
- For Gaussian entries the fourth moment term vanishes and $\beta = 5 \sum_i 1/n_i$; with all widths equal and proportional to $d$, the variance is of order one in the ratio $d/n$, so the fluctuations of the log-norm stay of order one as the depth grows.