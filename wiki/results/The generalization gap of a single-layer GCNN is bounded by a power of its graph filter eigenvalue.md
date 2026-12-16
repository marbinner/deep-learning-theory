---
type: result
summary: With probability 1-δ, the expected generalization gap of a single-layer GCNN trained by SGD for T iterations is at most O((μ_G^max)^{2T})/n plus a confidence term times sqrt(log(1/δ)/(2n)).
rigor: proved
kind: theorem
provenance: published
source: "[[verma2019stability]]"
locator: "Theorem 1 (Section 3.2)"
assumes: ["[[Single-layer graph convolutional network]]", "[[Lipschitz and smooth activation]]", "[[Lipschitz smooth bounded loss]]", "[[One-hop ego-graphs as training examples]]", "[[Normalized graph signals on ego-graphs]]", "[[Stochastic gradient descent (definition)]]"]
independent-of: [target, initialization, regime]
quantity: ["[[Generalization gap (definition)]]"]
architectures: ["[[Graph neural networks]]"]
review: draft
---

Let $A_S$ be a [[Single-layer graph convolutional network|single-layer GCNN]] with graph filter $g(Q)$ trained by [[Stochastic gradient descent (definition)|SGD]] for $T$ iterations on a training set $S$ of $n$ one-hop ego-graphs whose graph signals are normalized, $\lVert h_v\rVert_2=1$, with activation and loss that are Lipschitz and smooth and with loss bounded by $M$. Let $\mu_G^{\max}$ be the largest absolute eigenvalue of the filter, and let $R(A_S)$ and $\hat R(A_S)$ be its risk and empirical risk. Then for every $\delta\in(0,1)$, with probability at least $1-\delta$ over the draw of $S$,

$$\mathbb{E}_{\mathrm{SGD}}\big[R(A_S)-\hat R(A_S)\big]\le\frac{1}{n}O\big((\mu_G^{\max})^{2T}\big)+\Big(O\big((\mu_G^{\max})^{2T}\big)+M\Big)\sqrt{\frac{\log(1/\delta)}{2n}},$$

where the expectation is over the randomness of SGD.

```quote
#### Theorem 1 ( GCNN Generalization Gap ).

Let $A_{S}$ be a single layer GCNN model equipped with the graph convolution filter $g(L)$, and trained on a dataset $S$ using the SGD algorithm for $T$ iterations. Let the loss & activation functions be Lipschitz-continuous and smooth. Then the following expected generalization gap holds with probability at least $1-\delta$, with $\delta\in(0,1)$,

$$\begin{split}\mathbf{E}_{\textsc{sgd}}[R(A_{S})-R_{emp}(A_{S})]&\leq\frac{1}{m}\pazocal{O}\big((\lambda_{G}^{\max})^{2T}\big)+\\
&\hskip 15.00002pt\Big(\pazocal{O}\big((\lambda_{G}^{\max})^{2T}\big)+M\Big)\sqrt{\frac{\log\frac{1}{\delta}}{2m}}\\
\end{split}$$

where the expectation $\mathbf{E}_{\textsc{sgd}}$ is taken over the randomness inherent in SGD, $m$ is the number of training samples and $M$ a constant depending on the loss function.
```

> [!notation]
> - $A_S$ — the single-layer GCNN trained on the sample $S$ by SGD.
> - $T$ — the number of SGD iterations.
> - $\delta$ — the failure probability of the bound, in $(0,1)$.
> - $g(Q)$ — the graph filter of the single-layer GCNN.
> - $h_v$ — the graph signal, the vector of node features on the one-hop ego-graph at node $v$; the source writes it `$\mathbf{h}_{\mathbf{x}}$`.

## Proof

The source proves the theorem in its Section 3.4 by combining [[A single-layer GCNN trained by SGD is uniformly stable with parameter bounded by its graph filter eigenvalue|Theorem 3]], which bounds the uniform stability parameter $\beta_n$ of the single-layer GCNN, with the standard uniform-stability generalization bound of its Theorem 2: a $\beta_n$-uniformly stable randomized algorithm with loss in $[0,M]$ satisfies with probability at least $1-\delta$ an expected generalization gap bounded by $2\beta_n+(4n\beta_n+M)\sqrt{\log(1/\delta)/(2n)}$. Substituting the stability bound yields the displayed inequality.

## Remarks

The source writes the sample size as `$m$` and uses `$\mathcal{O}$`; here it is $n$ and $O$. The expectation is over the randomness of SGD only, with the parameter initialization held fixed. The source remarks that if $\mu_G^{\max}$ is independent of graph size the generalization gap decays as $O(1/\sqrt n)$, whereas filters with eigenvalues growing with graph size do not give such a decay.
