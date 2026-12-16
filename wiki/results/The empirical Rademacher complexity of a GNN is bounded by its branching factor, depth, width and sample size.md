---
type: result
summary: The empirical Rademacher complexity of the margin-loss class of a mean-field GNN is bounded in terms of the branching factor, depth, embedding width, parameter bounds and sample size.
rigor: proved
kind: proposition
provenance: published
source: "[[garg2020generalization]]"
locator: "Proposition 7 (Section 5.2)"
assumes: ["[[Mean-field message-passing GNN]]", "[[Lipschitz and bounded GNN update functions]]", "[[Graphs of bounded degree]]", "[[Node features of bounded norm]]", "[[Margin loss on the graph prediction]]", "[[Binary classification task]]"]
independent-of: [initialization, algorithm, regime]
quantity: ["[[Rademacher complexity (definition)]]"]
architectures: ["[[Graph neural networks]]"]
review: draft
---

Let $\mathcal{T}=\{\tau_1,\dots,\tau_n\}$ be a sample of $n$ node-wise computation trees of depth $L$ and branching factor at most $\Delta$, and let $\mathcal{J}_\gamma$ be the class of functions that map a tree-label pair to the margin loss of margin $\gamma$ of the GNN prediction. Define the percolation complexity

$$\mathcal{C}:=C_\rho C_g C_\varphi U_2,$$

and the quantities

$$M=C_\varphi\frac{(\mathcal{C}\Delta)^L-1}{\mathcal{C}\Delta-1},\qquad Z=C_\varphi U_1 C_x+C_\varphi U_2 C_{\mathrm{agg}},\qquad C_{\mathrm{agg}}\le C_\rho C_g\Delta\min\{M_\varphi\sqrt r,\ U_1 C_x M\},$$

$$Q=24 C_\beta\sqrt n\max\{Z,\ M\sqrt r\max\{C_x U_1,\ C_{\mathrm{agg}}U_2\}\}.$$

Then the empirical Rademacher complexity of $\mathcal{J}_\gamma$ on $\mathcal{T}$ satisfies

$$\hat{\operatorname{Rad}}_n(\mathcal{J}_\gamma)\le \frac{4}{\gamma n}+\frac{24r C_\beta Z}{\gamma\sqrt n}\sqrt{3\log Q}.$$

```quote
We define the percolation complexity of our GNNs to be $\mathcal{C}\triangleq C_{\rho}C_{g}C_{\phi}B_{2}$.
We now bound $\hat{\mathcal{R}}_{\mathcal{T}}(\mathcal{J}_{\gamma})$, when each tree $t_{j}\in\mathcal{T}$ has a branching factor (i.e., maximum number of neighbors for any node) at most $d$, and $\mathcal{J}_{\gamma}$ maps each $(t,y)$ pair to $\mathrm{loss}_{\gamma}(-p(f_{c}(t;\Theta),y))$.

#### Proposition 7 .

The empirical Rademacher complexity of $\mathcal{J}_{\gamma}$ with respect to $\mathcal{T}$ is

$\displaystyle\hat{\mathcal{R}}_{\mathcal{T}}(\mathcal{J}_{\gamma})\leq\dfrac{4}{\gamma m}+\dfrac{24rB_{\beta}Z}{\gamma\sqrt{m}}\sqrt{3\log Q}~,~~\text{where}$

$$Q=24B_{\beta}\sqrt{m}\max\{Z,M\sqrt{r}\max\{B_{x}B_{1},\overline{R}B_{2}\}\},$$

$$M=C_{\phi}\dfrac{\left(\mathcal{C}d\right)^{L}-1}{\mathcal{C}d-1}~,~~~Z=C_{\phi}B_{1}B_{x}+C_{\phi}B_{2}\overline{R}~,$$

$$\overline{R}\leq C_{\rho}C_{g}d\min\left\{b\sqrt{r},B_{1}B_{x}M\right\}~.$$
```

> [!notation]
> - $\mathcal{T}$ — the sample of $n$ node-wise computation trees.
> - $\tau_j$ — a tree of the sample.
> - $\mathcal{J}_\gamma$ — the class of functions mapping a tree-label pair to the margin loss of margin $\gamma$; the source writes it `$\mathcal{J}_{\gamma}$`.
> - $\mathcal{C}$ — the percolation complexity $C_\rho C_g C_\varphi U_2$; the source writes it `$\mathcal{C}$`.
> - $M$ — the geometric growth factor of the embedding bound, $\big((\mathcal{C}\Delta)^L-1\big)/(\mathcal{C}\Delta-1)$ times $C_\varphi$.
> - $Z$ — the bound $C_\varphi U_1 C_x+C_\varphi U_2 C_{\mathrm{agg}}$ on the norm of the embedding before the readout.
> - $C_\varphi$ — the Lipschitz constant of the nonlinearity; $C_\rho$ and $C_g$ are the Lipschitz constants of the aggregation map and transformed-neighbor map, $C_x$ is the bound on node features, $C_\beta$ is the bound on the readout weights and $C_{\mathrm{agg}}$ is the bound on the aggregated neighbor representation, which the source writes `$\overline{R}$`.
> - $Q$ — the covering-number parameter in the entropy integral; it involves $M$, $Z$ and the bounds on the node features and weights.
> - $\hat{\operatorname{Rad}}_n$ — the empirical [[Rademacher complexity (definition)|Rademacher complexity]] on $n$ examples.

## Proof

The source proves the proposition in its Appendix using covering numbers and a form of Dudley's entropy integral. It first shows that the map from parameters to predictions on a tree is Lipschitz and obtains a covering of the parameter class; then it bounds the covering number of the margin-loss class on trees with the spectral recurrence encoded in $M$, $Z$, $Q$ and $C_{\mathrm{agg}}$, and integrates the covering number to bound the empirical Rademacher complexity.

## Remarks

The source writes the sample size as `$m$`, the branching factor as `$d$`, the weight-norm bounds as `$B_1,B_2$`, the feature bound as `$B_x$`, the readout bound as `$B_\beta$` and the aggregate bound as `$\overline{R}$`; this note writes $n,\Delta,U_1,U_2,C_x,C_\beta,C_{\mathrm{agg}}$ for them, to follow the wiki's notation. The bound holds for any fixed parameters in the class, so it does not depend on initialization, training algorithm or a regime. Combining it with [[The empirical Rademacher complexity of GNNs is bounded by that of their computation trees]] and the standard margin bound of the source yields the paper's data-dependent generalization bound for GNNs.
