---
type: assumption
summary: "The maximal symmetry is estimated by minimizing empirical risk over a finite cover of closed connected subgroups on an independent sample, then the base estimator is symmetrized over the selected subgroup."
axis: algorithm
source: "[[christie2024symmetry]]"
locator: "Section 4.2, Eq. (4.8)"
review: draft
---

For each orbit-dimension stratum $\mathcal{C}_\ell(\mathcal{G})$ of closed connected subgroups, take a finite $\delta$-cover $\{G_i^\ell\}_{i=1}^{k_\ell}$. On an independent copy of the data (or a data split), choose the error-minimizing subgroup
$$\hat G_\delta=\arg\min_{G\in\cup_\ell\{G_i^\ell\}}\hat{\mathcal{E}}\bigl(P_{\rho(G)}f_n\bigr),$$
where $P_{\rho(G)}$ is the orbit average over the partial symmetrization distribution of $G$ and $\hat{\mathcal{E}}$ is the empirical squared error. The final estimator is $P_{\rho(\hat G_{\delta_n})}f_n$, with a sample-dependent cover radius $\delta_n$.

```quote
Since $K(\mathcal{G})$ is totally bounded under the metric $d_{\mathrm{Haus}(U)}$ each stratum $K_{\ell}(\mathcal{G})$ is totally bounded too (as every subset of a totally bounded set is totally bounded, see lemma A.4). So take any $\delta>0$. For each $\ell$, pick a finite set $\{G_{i}^{\ell}\}_{i=1}^{k_{\ell}}$ such that for all $G\in K_{\ell}(\mathcal{G})$, there exists a $G_{i}^{\ell}$ with $d_{U}(G,G_{i})\leq\delta$. We then take our estimate, the (Global) Error Minimising Symmetry of $G_{\max}(f,\mathcal{G})$ as:

$$\hat{G}_{\delta}=\underset{G\in\cup_{\ell}\{G_{i}^{\ell}\}}{\mathrm{argmin}}\hat{\mathcal{E}}(S_{\rho(G)}f_{n})=\underset{G\in\cup_{\ell}\{G_{i}^{\ell}\}}{\mathrm{argmin}}\sum_{i=1}^{n}(Y_{i}^{\prime}-S_{\rho^{X_{i}^{\prime}}_{m}(G)}f_{n}(X_{i}^{\prime}))^{2}$$

(4.8)

Where the empirical error is taken from an iid copy of the dataset $\mathcal{D}$ used in each $f_{n}$, given by $\mathcal{D}^{\prime}=\{(X_{i}^{\prime},Y_{i}^{\prime})\}_{i=1}^{n}$. In the random design context this could be from a split of the data into two iid pieces.
```

> [!notation]
> - $\mathcal{G}$ — the ambient locally compact Lie group of transformations.
> - $\hat{\mathcal{E}}$ — the empirical squared error on an independent sample.
> - $G$ — a closed connected subgroup of the ambient transformation group.
> - $\mathcal{C}$ — a stratum of closed connected subgroups whose principal orbits have a fixed dimension.
> - $\delta$ — the radius of the finite cover of the subgroup strata; $\delta_n$ is its sample-dependent value.
> - $\hat G_\delta$ — the error-minimizing subgroup selected from the cover.
> - $P$ — the partial symmetrization operator averaging over a distribution on a subgroup; the source writes it `S_{\rho(G)}`.
> - $\rho$ — a probability distribution on a subgroup.
> - $\mathcal{E}$ — the empirical squared error on an independent sample.

## Remarks

- The source writes the symmetrization operator as `S_{\rho(G)}`; this note writes $P_{\rho(G)}$, because the wiki uses $S$ for the training sample.
- The source states that using an independent copy or a split of the data is wasteful in finite samples when the target has no symmetry (Section 6.2); it also leaves out non-connected subgroups from its search (Section 6.2).
