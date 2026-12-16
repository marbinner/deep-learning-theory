---
type: assumption
summary: "The observation of the contextual stochastic block model is Gaussian: the graph entries are Gaussian around the planted rank-one signal instead of Bernoulli."
axis: data
source: "[[deshpande2018contextual]]"
locator: "Eqs. (8), (9) and the paragraph before them"
models: ["[[Contextual stochastic block model]]"]
assumes: ["[[A two-cluster contextual block model with known strengths]]"]
review: draft
---

The inputs are the pair $(A, C)$ of the **Gaussian observation model** of the [[Contextual stochastic block model (definition)|contextual stochastic block model]]: conditional on the planted assignment $v$ and the latent direction $u$, the entries of the symmetric matrix $A$ are independent Gaussians with mean $\psi v_i v_j / n$ and variance $1/n$ off the diagonal, and the covariate matrix has columns $C_{\cdot i} \sim \mathcal{N}(\sqrt{\zeta}\, v_i u/\sqrt{n},\, I_p/p)$. The graph observation $A^G$ of the two-cluster model is replaced by $A$, which is the planted matrix $\psi v v^\top / n$ corrupted by Gaussian noise; the source writes the parameters as `$\lambda$`, `$\mu$`, where this wiki writes $\psi$ and $\zeta$.

```quote
In order to establish this result, we consider a modification of the original model in (1), (2), which is of independent interest. Suppose, conditional on $v\in\{\pm 1\}$ and the latent vector u we observe (A,B) as follows: [...] This model differs from (1), in that the graph observation $A^{G}$ is replaced by the observation A which is equal to $\lambda vv^{{\sf T}}/n$, corrupted by Gaussian noise.
```

> [!notation]
> - $A$ — the symmetric matrix of Gaussian graph observations; the source writes its off-diagonal entries as `$A_{ij}$`.
> - $C$ — the $p \times n$ matrix of the covariates, one column per node; the source writes it `B`, which this wiki uses for the batch size.
> - $v$ — the planted two-cluster assignment, a vector in $\{\pm 1\}^n$.
> - $u$ — the latent direction shared by the covariates of a cluster.
> - $Z_i$ — the covariate noise of node $i$, with independent standard normal entries.
> - $G$ — the graph on the $n$ nodes.
> - $\nu$ — the average degree of the graph; the source writes it `d`, which this wiki uses for the input dimension.
> - $\psi$ — the normalized degree separation, the planted signal in the graph; the source writes it `$\lambda$`, which this wiki uses for the strength of a penalty.
> - $\zeta$ — the covariate signal strength, the planted signal in the covariates; the source writes it `$\mu$`.
> - $c_{\mathrm{in}}$, $c_{\mathrm{out}}$ — the within-cluster and across-cluster edge probabilities, scaled by $n$.
> - $\gamma$ — the limit of $n/p$: the ratio of the graph's vertices to the covariate dimension; the sources write $p/n \to 1/\gamma$ (deshpande2018contextual) and $n/p \to \gamma$ (lu2020contextual), the same limit.

## Remarks

- The condition restricts the data: the same planted partition and the same covariate model, with the Bernoulli edges of the graph replaced by Gaussian entries. A result stated for this model is not stated for the graph model of the two-cluster assumption.
- The Gaussian observation model generalizes the rank-one deformations of random matrices and the two-state synchronization model, as the source notes; it is the model in which [[deshpande2018contextual]] proves its threshold exactly (Theorem 6).
- The source proves that the Gaussian model captures the large-degree behaviour of the graph model through its universality Theorem 5: the mutual information and the MMSE of the two models converge as the average degree tends to infinity.
- The source's Eq. (8) writes the diagonal entries with the same law; the display above states the off-diagonal case, the one the threshold concerns.