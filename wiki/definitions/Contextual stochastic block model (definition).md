---
type: definition
kind: object
summary: "A sparse two-cluster graph whose edge probability depends on the planted partition, together with node covariates that are Gaussian around one shared direction; the model whose detection threshold is the sum of the two signals."
aliases: [Contextual SBM, CSBM, Contextual stochastic block model (object)]
axis: [data, target]
source: "[[deshpande2018contextual]]"
locator: "Section 2, Eqs. (1)-(3)"
models: ["[[Contextual stochastic block model]]"]
review: draft
---

The **contextual stochastic block model** is a pair of observations on $n$ nodes: a graph $G$ whose adjacency matrix $A^G$ has independent entries with

$$\mathbb{P}(A^G_{ij} = 1) = \begin{cases} c_{\mathrm{in}}/n, & v_i = v_j, \\ c_{\mathrm{out}}/n, & v_i \ne v_j, \end{cases} \qquad c_{\mathrm{in}} = \nu + \psi\sqrt{\nu}, \quad c_{\mathrm{out}} = \nu - \psi\sqrt{\nu},$$

and a covariate matrix $C$ whose columns are

$$c_i = \sqrt{\zeta/n}\, v_i u + Z_i/\sqrt{p},$$

where $v \in \{\pm 1\}^n$ is the planted two-cluster assignment of the nodes, $u \sim \mathcal{N}(0, I_p/p)$ is one latent direction shared by the covariates of a cluster, and $Z_i \in \mathbb{R}^p$ has independent standard normal entries. The parameters $\nu$, $\psi$, $\zeta$ are the average degree, the normalized degree separation and the covariate signal strength. Two nodes in the same cluster are slightly more likely to be connected and have slightly positively correlated covariates; two nodes in different clusters are the other way round.

```quote
We will focus on the simple case where the n objects form two latent clusters of approximately equal size, labeled + and −. Let $v\in\{\pm 1\}^{n}$ be the vector encoding this partitioning. Then, the observed data is a pair of matrices $(A^{G},B)$, where $A^{G}$ is the adjacency matrix of the graph G and $B\in\mathbb{R}^{p\times n}$ is the matrix of covariate information. [...] where $Z_{i}\in\mathbb{R}^{p}$ has independent standard normal entries. It is convenient to parametrize the edge probabilities by the average degree d and the normalized degree separation $\lambda$: [...] Here d, $\lambda$, $\mu$ are parameters of the model which, for the sake of simplicity, we assume to be fixed and known.
```

> [!notation]
> - $A^G$ — the adjacency matrix of the graph.
> - $C$ — the $p \times n$ matrix of the covariates, one column per node; the source writes it `B`, which this wiki uses for the batch size.
> - $c_i$ — the covariate vector of node $i$; the source writes it `b_i`.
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

- The definition is the model the source studies: two balanced clusters, known parameters, Gaussian covariates around one direction. The target it fixes is the planted partition $v$; a result about the model says how well $v$ can be recovered from $(A^G, C)$.
- The model combines the two observation models whose thresholds were known before it: the stochastic block model, whose sparse version has the threshold $\psi \ge 1$ (Theorem 1 of the source, from prior work), and the spiked covariance model of [[Spiked covariance model (definition)|spiked covariance]], whose weak recovery threshold is $\zeta > \sqrt{\gamma}$ (Theorem 2 of the source, from prior work). The threshold of the combination is the sum of the two signals, $\psi^2 + \zeta^2/\gamma > 1$, which is Claim 3 of the source and the subject of this page.
- The proportional limit is $p, n \to \infty$ with $p/n \to 1/\gamma$, so that $\gamma$ is the limit of $n/p$, the ratio of the graph's vertices to the covariate dimension; the source writes the covariate noise as $Z_i/\sqrt{p}$, which makes the covariates of two nodes in different clusters negatively correlated.
- The source writes the covariate matrix as `B` and the covariate vector as `b_i`, letters this wiki reserves for the batch size and the bias vector; this note writes them $C$ and $c_i$. Its `d`, `$\lambda$`, `$\mu$` are written here $\nu$, $\psi$, $\zeta$, because this wiki uses $d$ for the input dimension, `$\lambda$` for a penalty strength and `$\mu$` for other quantities.
- The Gaussian observation model of [[The Gaussian observation model]], in which the graph entries are Gaussian instead of Bernoulli, is the large-degree limit of this definition; the source proves the two agree in mutual information and MMSE as the average degree tends to infinity (Theorem 5 of the source).
- [[A two-cluster contextual block model with known strengths]] is the assumption that states this model as a condition on the inputs; a result that holds under that assumption holds in this model.