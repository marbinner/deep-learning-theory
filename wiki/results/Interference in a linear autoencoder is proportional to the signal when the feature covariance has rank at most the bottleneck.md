---
type: result
summary: At the optimum of a tied-weight linear autoencoder, when the feature covariance has rank at most the bottleneck, the interference on each feature is a nonnegative multiple of its signal.
rigor: proved
kind: proposition
provenance: published
source: "[[prieto2026from]]"
locator: "Section 3.1, Eqs. (4)–(5)"
assumes: ["[[Tied-weight autoencoder]]", "[[Squared reconstruction error of a tied-weight autoencoder]]", "[[Feature covariance rank at most the bottleneck]]"]
independent-of: [target, initialization, algorithm, regime]
shows: ["[[Linear superposition]]"]
uses: ["[[Per-feature coefficient of determination]]"]
models: ["[[Linear autoencoder]]"]
review: draft
---

Consider a [[Tied-weight autoencoder]] with identity activation on a feature vector $x \in \mathbb{R}^d$ with covariance $\Sigma = \mathbb{E}[x x^\top]$ and bottleneck $m<d$. Write the columns of the encoder as $E_{\cdot,1},\dots,E_{\cdot,d}$ and let $P = E^\top E$ be the optimal reconstruction map. At a global minimum of the expected squared reconstruction error, $P$ is the orthogonal projector onto the top-$m$ principal subspace of $\Sigma$. For feature $j$, the reconstruction is

$$\hat x_j = \lVert E_{\cdot,j} \rVert^2 x_j + \sum_{k\neq j} \langle E_{\cdot,j}, E_{\cdot,k} \rangle x_k + \nu_j,$$

and the interference term is $\mathcal{I}_j = \sum_{k\neq j}\langle E_{\cdot,j},E_{\cdot,k}\rangle x_k$. With the optimal bias absorbed into centering and $\varepsilon_j = x_j - \hat x_j$ denoting the reconstruction residual,

$$\mathcal{I}_j = (1-P_{jj})x_j - \varepsilon_j.$$

If the covariance satisfies [[Feature covariance rank at most the bottleneck]], then $\varepsilon_j=0$ for every $j$, and therefore

$$\mathcal{I}_j = (1-P_{jj})x_j.$$

Since $P$ is an orthogonal projector, $0\le P_{jj}\le 1$, so the interference on feature $j$ is a nonnegative multiple of the signal $x_j$ rather than an independent or opposing term. In particular, if $P_{jj}=1$ the feature has no interference, while if $P_{jj}<1$ its missing self-weight is supplied by the correlated features through the off-diagonal entries $P_{jk}=\langle E_{\cdot,j},E_{\cdot,k}\rangle$.

```quote
the optimal map $\mathbf{P}=\mathbf{W}^{\top}\mathbf{W}$ is the orthogonal projector onto the top-$m$ principal components of $\mathbf{\Sigma}$ (Baldi and Hornik, 1989; Jolliffe, 2002). Defining the reconstruction residual $\varepsilon_{i}=f_{i}-\hat{f}_{i}$, we can rearrange Equation 4 to isolate interference:
$$\mathcal{I}_{i}=(1-\|\mathbf{w}_{i}\|^{2})f_{i}-\varepsilon_{i}.$$
When $\mathrm{rank}(\mathbf{\Sigma})\leq m$, the data lies in the principal subspace, so $\varepsilon=0$ and $\mathcal{I}_{i}=(1-P_{ii})f_{i}$. In this case, interference is proportional to the signal rather than opposed to it.
```

> [!notation]
> - $E$ — the encoder matrix of the autoencoder.
> - $P$ — the optimal reconstruction map $E^\top E$, an orthogonal projector of rank at most $m$; $P_{jj}$ is its diagonal entry for feature $j$.
> - $\mathcal{I}_j$ — the interference on feature $j$: the sum of contributions from the other features.
> - $\varepsilon_j$ — the reconstruction residual of feature $j$, $x_j-\hat x_j$.

## Proof

The source derives this in Section 3.1. For a tied-weight autoencoder, the reconstruction of feature $j$ splits into its signal $\lVert E_{\cdot,j}\rVert^2 x_j$ and its interference $\sum_{k\neq j}\langle E_{\cdot,j},E_{\cdot,k}\rangle x_k$ plus bias (Eq. (4)). For the linear autoencoder, optimality of the orthogonal projection $P=E^\top E$ onto the top-$m$ principal subspace and the definition $\varepsilon_j=x_j-\hat x_j$ give $\mathcal{I}_j=(1-P_{jj})x_j-\varepsilon_j$ (Eq. (5)). Under [[Feature covariance rank at most the bottleneck]], the data lie in that subspace, so the residual $\varepsilon_j$ vanishes for all $j$ and $\mathcal{I}_j=(1-P_{jj})x_j$. The bound $0\le P_{jj}\le1$ is the standard property of an orthogonal projector.

## Remarks

- The result is about the population covariance and the global optimum of a linear autoencoder. The source notes that with finite data $P$ reflects the sample covariance, so on test samples whose correlations differ from the training distribution the interference is imperfectly aligned with the signal (Section 3.1).
- When the covariance is only approximately low-rank, the residual $-\varepsilon_j$ remains. The source's account is that the geometry still aligns most interference with the signal, while a ReLU and negative bias suppress the residual false positives (Sections 3.1 and 3.2).
- The source's symbol `W` is the encoder $E$ here, its `\mathbf{P}` is $P$, and its `f_i` is $x_j$; the proof uses the source's principal-component optimality statement rather than reproving it.
