---
type: result
summary: For a single-layer GCNN trained by SGD for T iterations, the uniform stability parameter is bounded by a constant times (μ_G^max)^2 times a geometric sum, divided by n.
rigor: proved
kind: theorem
provenance: published
source: "[[verma2019stability]]"
locator: "Theorem 3 (Section 3.4)"
assumes: ["[[Single-layer graph convolutional network]]", "[[Lipschitz and smooth activation]]", "[[Lipschitz and smooth loss]]", "[[One-hop ego-graphs as training examples]]", "[[Normalized graph signals on ego-graphs]]", "[[Stochastic gradient descent (definition)]]"]
independent-of: [target, initialization, regime]
quantity: ["[[Uniform stability parameter]]"]
architectures: ["[[Graph neural networks]]"]
review: draft
---

Let a [[Single-layer graph convolutional network|single-layer GCNN]] be trained by [[Stochastic gradient descent (definition)|SGD]] on a graph for $T$ iterations with learning rate $\eta$, using training examples that are one-hop ego-graphs with normalized graph signals $\lVert h_v\rVert_2=1$ on each training ego-graph, an activation $\varphi$ that is Lipschitz and smooth with constants $\alpha_\varphi,\nu_\varphi$, and a loss $\ell$ that is Lipschitz and smooth with constants $\alpha_\ell,\nu_\ell$. Let $\mu_G^{\max}$ be the largest absolute eigenvalue of the graph filter. Then the trained model is uniformly stable in the source's convention with parameter $\beta_n$ satisfying

$$\beta_n\le\frac{\eta\,\alpha_\ell\,\alpha_\varphi\,\nu_\ell\,(\mu_G^{\max})^2}{n}\sum_{1\le t\le T}\Big(1+\eta\,\nu_\ell\,\nu_\varphi\,(\mu_G^{\max})^2\Big)^{t-1}.$$

```quote
#### Theorem 3 ( GCNN Uniform Stability ).

Let the loss & activation be Lipschitz-continuous and smooth functions. Then a single layer GCNN model trained using the SGD algorithm for $T$ iterations is $\beta_{m}-$uniformly stable, where

$$\beta_{m}\leq\Big(\eta\alpha_{\ell}\alpha_{\sigma}\nu_{\ell}(\lambda_{G}^{\max})^{2}\sum_{t=1}^{T}\big(1+\eta\nu_{\ell}\nu_{\sigma}(\lambda_{G}^{\max})^{2}\big)^{t-1}\Big)/m.$$
```

> [!notation]
> - $T$ — the number of SGD iterations.
> - $\beta_n$ — the uniform stability parameter in the source's convention, in which replacing one training example changes the expected loss of the learned model by at most $2\beta_n$; the source writes it `$\beta_m$`.
> - $\alpha_\varphi$ — the Lipschitz constant of the activation, and $\alpha_\ell$ the Lipschitz constant of the loss.
> - $\nu_\varphi$ — the smoothness constant of the activation, and $\nu_\ell$ the smoothness constant of the loss.
> - $h_v$ — the graph signal, the vector of node features on the one-hop ego-graph at node $v$; the source writes it `$\mathbf{h}_{\mathbf{x}}$`.

## Proof

The source proves the theorem in its Section 3.4, by adapting the stability analysis of Hardt et al. to a single-layer GCNN. It splits the argument in two parts: first it bounds the effect of replacing one training ego-graph on the graph-convolution output through the Lipschitz and smoothness constants of the activation and loss and the largest filter eigenvalue $\mu_G^{\max}$; then it bounds how far the SGD parameters move after one replacement, using the smoothness of the loss and activation and summing the geometric recurrence over the $T$ iterations.

## Remarks

The source writes the number of training samples as `$m$` and the activation constants as `$\alpha_{\sigma},\nu_{\sigma}$`; this note writes $n$ and $\alpha_\varphi,\nu_\varphi$. The dependence on $T$ is through the geometric sum, and the bound grows with powers of $\mu_G^{\max}$: if $\mu_G^{\max}$ is independent of graph size, the stability parameter has order $1/n$ and yields a generalization-gap bound of order $1/\sqrt n$; for an unnormalized adjacency filter the eigenvalue grows with graph size. The result is for a single-layer GCNN and for one-hop ego-graphs, with the same initialization used when one training point is replaced. A bounded-loss condition is a condition of Theorem 2, the stability-to-generalization bound used to derive Theorem 1, not of Theorem 3's hypotheses or proof.
