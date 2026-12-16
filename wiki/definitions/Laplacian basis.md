---
type: definition
kind: object
axis: architecture
summary: "The representation of a state by its entries in the first k eigenvectors of the graph Laplacian of a fixed policy, together with the induced truncated reward reconstruction."
source: "[[chandrasekar2026laplacian]]"
locator: "Section 3 and Appendix B.1.2, Equations (1), (12) and (13)"
uses: ["[[Discounted Markov decision process]]", "[[Graph total variation]]"]
review: draft
---

Let $M$ be a finite [[Discounted Markov decision process]] and let $g_0$ be a fixed policy with state transition probabilities $P_{g_0}(s,s')=\sum_{a}g_0(a\mid s)P(s'\mid s,a)$ and state stationary distribution $\nu_S$. Let the graph Laplacian be the symmetrized operator

$$L_{\mathrm{lap}}=I-P^{\mathrm{sym}},\qquad P^{\mathrm{sym}}=\frac12\left(P_{g_0}+P_{g_0}^{\ast}\right),$$

where $P_{g_0}^{\ast}$ is the time-reversed transition matrix with respect to $\nu_S$; its eigenvalues $0=\kappa_1\leq\kappa_2\leq\cdots\leq\kappa_{|\mathcal{S}|}$ are ordered and its eigenvectors $u_1,\dots,u_{|\mathcal{S}|}$ are orthonormal in $L^2(\nu_S)$. For $0<k\leq|\mathcal{S}|$, the **Laplacian basis** is the map $\upsilon:\mathcal{S}\to\mathbb{R}^k$ with components $\upsilon(s)=(u_1[s],\dots,u_k[s])$. For a reward function $r_{\mathrm{s}}:\mathcal{S}\to\mathbb{R}$, its reconstruction from the first $k$ eigenvectors is

$$\hat r_{\mathrm{s},k}(s)=\sum_{i=1}^{k}\langle r_{\mathrm{s}},u_i\rangle_{L^2(\nu_S)}u_i(s).$$

```quote
An MDP under a fixed policy $\pi$ induces a graph with states as vertices and transitions as edges. In the discrete case, the graph Laplacian is defined as $\mathbf{L}\,\dot{=}\,\mathbf{I}-f_{\text{sym}}(\mathbf{P}_{\!\pi})$, where $\mathbf{P}_{\!\pi}(s,s^{\prime})=\sum_{a\in\mathscr{A}}\pi(a|s)p(s^{\prime}|s,a)$ denotes the transition probability under $\pi$, and $f_{\text{sym}}$ symmetrizes $\mathbf{P}_{\!\pi}$ by averaging it with its time reversal (see Appendix B.1.2 for details). Let $\mathbf{e}_{i}$ denote the $i$-th eigenvector of $\mathbf{L}$, ordered by eigenvalue. [...]

The Laplacian representation is the mapping $\phi:\mathscr{S}\rightarrow\mathbb{R}^{k}$ ($0<k\leq|\mathscr{S}|$), defined by $\bm{\phi}(s)=[\mathbf{e}_{1}[s],\mathbf{e}_{2}[s],\dots,\mathbf{e}_{k}[s]]$, where $\mathbf{e}_{i}[s]$ denotes the $s$-th entry of eigenvector $\mathbf{e}_{i}$. The eigenvectors of $\mathbf{L}$ form an orthonormal basis for the state-space function class. Stacking representations across all states yields the Laplacian basis $\mathbf{\Phi}\in\mathbb{R}^{|\mathscr{S}|\times k}$. [...]
```

> [!notation]
> - $g_0$ — the fixed policy inducing the graph.
> - $P_{g_0}$ — the state transition probabilities under $g_0$.
> - $L_{\mathrm{lap}}$ — the graph Laplacian $I-P^{\mathrm{sym}}$.
> - $\nu_S$ — the stationary distribution of states under $g_0$.
> - $u_i$ — the $i$-th eigenvector of the graph Laplacian.
> - $\kappa_i$ — the $i$-th eigenvalue of the graph Laplacian, ordered from smallest.
> - $r_{\mathrm{s}}$ — a reward function depending on the state only.
> - $\hat r_{\mathrm{s},k}$ — the reconstruction of $r_{\mathrm{s}}$ from the first $k$ eigenvectors.
> - $\upsilon$ — the Laplacian basis map.

## Remarks

- The source writes the state space as `S`, the policy as `\pi`, the transition probabilities as `p`, the stationary state-space measure as `\rho`, the graph Laplacian as `L`, the eigenvectors as `e_i` and the eigenvalues as `\lambda_i`; this note writes $\mathcal{S}$, $g_0$, $P$, $\nu_S$, $L_{\mathrm{lap}}$, $u_i$ and $\kappa_i$, because `\pi` is the circle constant, `\rho` is a measure on state-action pairs in the related literature, `L` is the depth in the wiki and `\lambda` is the penalty strength. The source's symbol for the map is not the wiki's activation $\varphi$; this note writes $\upsilon$.
- The source defines the Laplacian directly from the time-reversed transition matrix in Appendix B.1.2 and uses the weighted inner product under its stationary measure; this note writes the inner product in $L^2(\nu_S)$.
