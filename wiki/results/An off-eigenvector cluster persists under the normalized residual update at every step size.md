---
type: result
summary: "In causal self-attention with a value matrix having distinct positive eigenvalues, a two-token off-eigenvector equilibrium is a hyperbolic sink and stays attracting under the normalized residual update for every positive step size."
rigor: proved
kind: theorem
provenance: published
source: "[[yi2026attention]]"
locator: "Theorem 3.1 and Lemma 2.3"
assumes: ["[[Causal self-attention flow]]", "[[Score and value matrices of the two-token off-eigenvector equilibrium]]", "[[Initial tokens in the basin of an off-eigenvector equilibrium]]"]
excludes: ["[[Token clustering]]"]
independent-of: [target, objective, algorithm, regime]
architectures: ["[[Transformers]]"]
about: ["[[Token dynamics as interacting particles]]"]
review: draft
---

Consider the [[Causal self-attention flow|causal self-attention flow]] with $V = \operatorname{diag}(8, 3)$ and score matrix $A$ equal to any of

$$A^{(0)} = \operatorname{diag}\!\left(0, \tfrac{25}{9}\log 2\right), \quad A^{(1)} = \operatorname{diag}\!\left(\tfrac{1}{10}, \tfrac{25}{9}\log 2 - \tfrac{2}{5}\right), \quad A^{(2)} = \operatorname{diag}\!\left(\tfrac{\log 2}{9}, \tfrac{7\log 2}{3}\right).$$

For two tokens, the configuration $(e_1, q)$ with $q = (-4/5, 3/5)$ is an equilibrium with attention weights $(1/3, 2/3)$ and attention vectors $h_1 = 8e_1$, $h_2 = 2q$. Its Jacobian has eigenvalues $-5$ and one further real eigenvalue, namely $\nu_0$, $\nu_1$ or $\nu_2$ for $A^{(0)}$, $A^{(1)}$ or $A^{(2)}$ respectively, all negative, so $(e_1, q)$ is a hyperbolic sink and every initialization in its open basin has $x_2(t) \to q$, which is at distance $\sqrt{2/5}$ from $-e_1$ and $\sqrt{18/5}$ from $e_1$. Moreover:

- $A^{(1)}$ and $A^{(2)}$ are positive definite, so they can be written as $A = Q^\top C$ with invertible tied $Q = C = (A^{(1)})^{1/2}$ or $(A^{(2)})^{1/2}$ and $\beta = 1$;
- for every $d \ge 3$ one can append distinct eigenvalues of $V$ and diagonal entries of $A$ to keep $(e_1, q)$ a hyperbolic sink, and for every $N \ge 2$ the first two tokens evolve independently of the others, so the $N$-token initializations with $x_2(t) \to q$ contain an open set;
- for every positive step size $\eta$, $(e_1, q)$ is an attracting fixed point of the normalized residual update $x_i \mapsto (x_i + \eta h_i)/\lVert x_i + \eta h_i \rVert$.

In particular, for every $d \ge 2$ and $N \ge 2$ there are value matrices with $d$ distinct positive eigenvalues, tied invertible queries and keys, and an open set of initializations for which the second token converges to neither the top eigenvector $e_1$ nor its antipode $-e_1$: consensus to one cluster does not occur from those initializations.

> [!notation]
> - $e_1$ — the first standard basis vector of $\mathbb{R}^{2}$ (embedded in $\mathbb{R}^{d}$).
> - $q$ — the off-axis equilibrium direction $(-4/5, 3/5)$.
> - $A^{(0)}, A^{(1)}, A^{(2)}$ — the three score matrices of the theorem.
> - $\nu_0$, $\nu_1$, $\nu_2$ — the second eigenvalue of the Jacobian for $A^{(0)}$, $A^{(1)}$, $A^{(2)}$ respectively.
> - $\gamma_i$ — the positive magnitude of a one-dimensional angular eigenvalue of the causal flow.

```quote
#### Theorem 3.1 (Stable off-eigenvector clusters) .

Let $d=n=2$, $V=\operatorname{diag}(8,3)$, and let $A$ be any of

$$A_{0}=\operatorname{diag}\!\Big(0,\tfrac{25}{9}\log 2\Big),\qquad A_{1}=\operatorname{diag}\!\Big(\tfrac{1}{10},\tfrac{25}{9}\log 2-\tfrac{2}{5}\Big),\qquad A_{2}=\operatorname{diag}\!\Big(\tfrac{\log 2}{9},\tfrac{7\log 2}{3}\Big).$$

The configuration $X^{\ast}=(e_{1},q)$, $q=(-\tfrac{4}{5},\tfrac{3}{5})$, is an equilibrium of (CSA) with attention
weights $(p_{21},p_{22})=(\tfrac{1}{3},\tfrac{2}{3})$ and $h_{1}=8e_{1}$, $h_{2}=2q$. Its Jacobian has the eigenvalues $-5$ and

$$\nu_{0}=\tfrac{6}{5}-\tfrac{64}{15}\log 2,\qquad\nu_{1}=\tfrac{258}{125}-\tfrac{64}{15}\log 2,\qquad\nu_{2}=\tfrac{6}{5}-\tfrac{248}{75}\log 2$$

for $A_{0},A_{1},A_{2}$ respectively, all negative; so $X^{\ast}$ is a hyperbolic sink, and every initialization in its open
basin has $x_{2}(t)\to q$, which is at distance $\sqrt{2/5}$ from $-e_{1}$ and $\sqrt{18/5}$ from $e_{1}$. Moreover:

- (i)

$A_{1}$ and $A_{2}$ are positive definite, so $A=Q^{\top}K$ with $Q=K=A^{1/2}$ invertible ($\beta=1$).

[...]

- (iii)

(Discrete updates.) For every step size $\eta>0$, $X^{\ast}$ is an attracting fixed point of the normalized
residual update of Lemma 2.3.

In particular, for every $d\geq 2$ and $n\geq 2$ there are value matrices with $d$ distinct positive eigenvalues, tied
invertible queries and keys, and an open set of initializations for which $x_{2}(t)$ converges to neither $\xi=e_{1}$ nor
$-\xi$.
```

## Remarks

- The source's causal attention flow has triangular structure: token 1 attends only to itself, so its direction follows the leading eigenvector of $V$, but the second token can be held at a direction that is not an eigenvector by the query-key geometry ([[yi2026attention]]).
- The residual update statement comes from Lemma 2.3 of the source: for a causal equilibrium with $1+\eta\alpha_i > 0$ the normalized residual update fixes it, and when the one-dimensional angular block has eigenvalue $-\gamma_i$ with $0 < \gamma_i \le 2\alpha_i$, the multiplier $1 - \eta\gamma_i/(1+\eta\alpha_i)$ lies in $(-1,1)$ for every $\eta > 0$ ([[yi2026attention]]).
- The theorem disproves the two-cluster conjecture of Karagodin et al. that for value matrices with distinct positive eigenvalues every token converges to one of the top eigendirections, and the same paper proves consensus in complementary regimes when the top eigenvalue is repeated ([[yi2026attention]]).
