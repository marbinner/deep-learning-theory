---
type: result
summary: For a single-hidden-layer ReLU network, any two parameter vectors of low risk are joined by a path along which the risk exceeds theirs by an amount that vanishes as the width grows.
rigor: proved
kind: theorem
provenance: published
source: "[[freeman2016topology]]"
locator: "Section 2.3.3, Theorem 2.4 and Corollary 2.5"
about: ["[[Mode connectivity]]"]
assumes: ["[[Single-hidden-layer ReLU network with a sparse readout]]", "[[ReLU]]"]
uses: ["[[Connecting curve between two parameter vectors]]"]
review: draft
---

Let the network and its risk be as in [[Single-hidden-layer ReLU network with a sparse readout]], with $m$ hidden units. Let $\theta_1, \theta_2 \in \mathcal{W}$ be two parameter vectors and let $\rho$ be a risk level with $R(\theta_1) \le \rho$ and $R(\theta_2) \le \rho$. Then there is a [[connecting curve between two parameter vectors|continuous path]] $\gamma$ from $\theta_1$ to $\theta_2$ such that

$$R(\gamma(s)) \le \max(\rho, \varepsilon) \quad \text{for all } s \in [0,1],$$

where $\varepsilon \ge 0$ is a risk gap that depends on the width $m$, on the data distribution and on the two endpoints, and $\varepsilon = O(m^{-1/d})$ as $m \to \infty$.

```quote
where $\Phi(x;\theta)$ encapsulates the feature representation that uses parameters $\theta\in{\mathbb{R}}^{S}$ and $\mathcal{R}(\theta)$ is a regularization term. [...] For convenience, in our analysis we will also use the oracle risk minimization: [...] For that purpose, we start with a characterization of the oracle loss, and for simplicity let us assume $Y\in{\mathbb{R}}$ and let us first consider the case with a single hidden layer and $\ell_{1}$ regularization [...]

[...] Given two parameter values $\theta^{A}=(W_{1}^{A},W_{2}^{A})\in\mathcal{W}$ and $\theta^{B}=(W_{1}^{B},W_{2}^{B})$ with $F_{o}(\theta^{\{A,B\}})\leq\lambda$, we show that there exists a continuous path $\gamma:[0,1]\to\mathcal{W}$ connecting $\theta^{A}$ and $\theta^{B}$ such that its oracle risk is uniformly bounded by $\max(\lambda,\epsilon)$, where $\epsilon$ decreases with model overparametrization.

#### Theorem 2.4 .

For any $\theta^{A},\theta^{B}\in\mathcal{W}$ and $\lambda\in{\mathbb{R}}$ satisfying $F_{o}(\theta^{\{A,B\}})\leq\lambda$, there exists a continuous path $\gamma:[0,1]\to\mathcal{W}$ such that $\gamma(0)=\theta^{A}$, $\gamma(1)=\theta^{B}$ and [...] where $C_{1}$ is an absolute constant depending only on $\kappa$ and $P$. [...] A consequence of Theorem 2.4 is that as $m$ increases, the model becomes asymptotically connected, as proven in the following corollary.

#### Corollary 2.5 .

As $m$ increases, the energy gap $\epsilon$ satisfies $\epsilon=O(m^{-\frac{1}{n}})$ and therefore the level sets become connected at all energy levels.
```

> [!notation]
> - $\rho$ — the risk level that both endpoints are below.
> - $\varepsilon$ — the risk gap: the largest amount by which the risk on the path may exceed the larger endpoint risk.

## Proof

The source proves the finite-width version in Appendix B.4. The path is built by concatenating six subpaths: from each endpoint to the best linear predictor with its first layer held fixed; from that predictor to a sparse approximation whose kept directions move by a small angle; and from the sparse approximation of one endpoint to the sparse approximation of the other. Subpaths that change only the readout are linear in a convex loss; the two subpaths that move the first-layer directions are bounded with Proposition 2.3, which says that the inner product of two ReLU features is close to the linear one when their directions are close. The resulting bound is the infimum over the number of kept units and the angle. Corollary 2.5 states that the gap is $O(m^{-1/d})$; its proof in Appendix B.5 picks a covering of the unit sphere and, by a pigeonhole argument, shows that the gap converges to zero as the width grows.

## Remarks

- The source's Theorem 2.4 states the finite-width gap explicitly: it is an infimum, over the number of hidden units kept and an angle by which their directions may move, of a maximum of the oracle risk `e(l)` of the best $l$-unit network, two compression risks `\delta` that hold the first layer fixed, and two compression risks `\delta` with the kept directions moved by at most that angle, plus a term `C_1\alpha+O(\alpha^{2})` linear in the angle, with `C_1` an absolute constant depending only on `\kappa` and `P` (equations (10) and (11), lines 311-320). The statement above gives the corollary that follows as the width grows.
- The result is about the risk on the data distribution, not the training loss on a finite sample. The source says that the extension to empirical risk requires replacing the distribution by the empirical measure and reexamining the asymptotic analysis.
- The path is constructed in the proof. The theorem does not say that gradient descent, or the curve-finding procedures of [[garipov2018loss]] and [[draxler2018essentially]], find such a path.
- The source writes the input dimension as `n`, the oracle risk as `F_o`, the risk level as `\lambda` and the gap as `\epsilon`; they are $d$, $R$, $\rho$ and $\varepsilon$ here.
- The theorem is for one hidden layer. The source's Section 2.3.1 gives a two-hidden-unit example in which every path between two low-risk parameter vectors passes through a point of risk at least $1/2$.
