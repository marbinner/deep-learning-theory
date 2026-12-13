---
type: result
summary: "A single softmax layer with the weights of Theorem 8 is a consistent in-context estimator of a target on a compact manifold, at a rate governed by the intrinsic dimension."
rigor: proved
kind: theorem
provenance: published
source: "[[tandon2026context]]"
locator: "Theorem 23, Eqs. (36) to (37)"
assumes: ["[[Inputs uniform on a compact manifold]]", "[[Noiseless labels]]", "[[Paired input and label tokens]]", "[[Squared loss]]"]
independent-of: [initialization, algorithm, regime]
uses: ["[[A softmax transformer layer implements normalized heat-kernel descent]]"]
architectures: ["[[Transformers]]"]
about: ["[[In-context learning as gradient descent]]"]
review: draft
---

Let $\mathcal{M}$ be a closed, smoothly embedded $d_{\mathrm{int}}$-dimensional manifold in $\mathbb{R}^{d}$ of positive reach and positive injectivity radius, and let $f^\star \colon \mathcal{M} \to \mathbb{R}$ be a continuous target with $\lVert f^\star \rVert_{\mathcal{L}^\infty(\mathcal{M})} = M^\star$. Draw the $n$ in-context examples $x_1, \dots, x_n$ i.i.d. from the uniform measure $\mu$ on $\mathcal{M}$ with the noiseless labels $y_i = f^\star(x_i)$, laid out as [[Paired input and label tokens|paired tokens]], and give one softmax layer the weights of [[A softmax transformer layer implements normalized heat-kernel descent]] with $r_0 = 1$ and $f_0 \equiv 0$, so that its prediction at the query is $f_1(x_{\text{query}})$. Fix the diffusion time $\tau \in (0, \tau_2]$, where $\tau_2$ is the constant of the setup of Theorem 19, which the source says depends only on the manifold and on $A$, and $\beta \in (0,1)$. If the context is large enough that $n(4\pi \tau)^{d_{\mathrm{int}}/2} \geq \frac{56}{3}\,\mathrm{vol}(\mathcal{M})\log(3/\beta)$, then with probability at least $1 - \beta$

$$\bigl|f_1(x_{\text{query}}) - (\mathrm{e}^{-\tau \Delta_{\mathcal{M}}} f^\star)(x_{\text{query}})\bigr| \;\leq\; M^\star\bigl(\varepsilon_\tau + 2\,\mathrm{vol}(\mathcal{M})\,\mathrm{Dev}_{\tau,n}\bigr), \qquad \mathrm{Dev}_{\tau,n} := \sqrt{\frac{2\kappa_\tau \log(6/\beta)}{n\,\mathrm{vol}(\mathcal{M})}} + \frac{4\kappa_\tau \log(6/\beta)}{3n},$$

with $\varepsilon_\tau = O(\tau \log^2(1/\tau))$ the per-layer error of Theorem 19 and $\kappa_\tau \leq 2(4\pi \tau)^{-d_{\mathrm{int}}/2}$. If moreover $f^\star \in C^2(\mathcal{M})$, then on the same event

$$\bigl|f_1(x_{\text{query}}) - f^\star(x_{\text{query}})\bigr| \;\leq\; M^\star\bigl(\varepsilon_\tau + 2\,\mathrm{vol}(\mathcal{M})\,\mathrm{Dev}_{\tau,n}\bigr) + \tau\,\lVert \Delta_{\mathcal{M}} f^\star \rVert_{\mathcal{L}^\infty(\mathcal{M})}.$$

Balancing the geometric bias $\varepsilon_\tau$, the smoothing bias $\tau\,\lVert \Delta_{\mathcal{M}} f^\star \rVert_\infty$ and the sampling error at $\tau \asymp n^{-2/(d_{\mathrm{int}}+4)}$ gives an error of order $n^{-2/(d_{\mathrm{int}}+4)}$ up to logarithmic factors: a rate governed by the intrinsic dimension $d_{\mathrm{int}}$ of the manifold and not by the ambient dimension $d$.

```quote
Let $x^{(1)},\dots,x^{(n)}$ be drawn i.i.d. from $\mu$ with labels $y^{(i)}=f^{*}(x^{(i)})$, and consider a single softmax layer with $r_{0}=1$ and $f^{E}_{0}\equiv 0$, whose prediction at the query is $f^{E}_{1}({x^{\text{query}}})$. Fix $A$ and $t_{2}$ as in Theorem 19, let $t\in(0,t_{2}]$ and $\beta\in(0,1)$, and fix a query ${x^{\text{query}}}\in\mathcal{M}$. [...] If $n(4\pi t)^{m/2}\geq\frac{56}{3}\,\mathrm{vol}(\mathcal{M})\log(3/\beta)$, then with probability at least $1-\beta$, [...] with $\varepsilon_{t}$ as in Theorem 19 and $\kappa_{t}\leq 2(4\pi t)^{-m/2}$. If moreover $f^{*}\in C^{2}(\mathcal{M})$, then on the same event [...] Balancing the terms with $t\asymp n^{-2/(m+4)}$ gives an error of order $n^{-2/(m+4)}$ up to logarithmic factors; this rate depends on the intrinsic dimension $m$ and not on the ambient dimension $d$.
```

> [!notation]
> - $\mathcal{M}$ — the data manifold: the closed, smoothly embedded manifold of positive reach and injectivity radius that the inputs of the task lie on, of intrinsic dimension $d_{\mathrm{int}}$ in the ambient space $\mathbb{R}^{d}$; the wiki's $m$ is a width, so the source's $m$ is written $d_{\mathrm{int}}$.
> - $\mu$ — the uniform (normalized Riemannian volume) measure on $\mathcal{M}$: the distribution the inputs are drawn from.
> - $M^\star$ — the sup norm of the target: $M^\star = \lVert f^\star \rVert_{\mathcal{L}^\infty(\mathcal{M})}$; the source writes it `F`.
> - $\beta$ — the failure probability: the confidence level of the bound, with probability at least $1 - \beta$.
> - $\tau$ — the diffusion time: the kernel time that sets the bandwidth of the estimator, written $\tau$ here because $t$ is the wiki's training time; the source writes it `t`.
> - $\tau_2$ — the upper bound on the diffusion time: the small time up to which the per-layer comparison of Theorem 19 holds, a constant the source says depends only on the manifold and on $A$; the source writes it `t_{2}`.
> - $\Delta_{\mathcal{M}}$ — the Laplace–Beltrami operator of $\mathcal{M}$: the intrinsic Laplacian whose heat semigroup $\mathrm{e}^{-\tau \Delta_{\mathcal{M}}}$ smooths the target.
> - $\varepsilon_\tau$ — the per-layer error of Theorem 19: the bound on the difference between the softmax and the intrinsic heat-kernel descent direction, $\varepsilon_\tau = O(\tau \log^2(1/\tau))$.
> - $\kappa_\tau$ — the kernel bound at time $\tau$: $\kappa_\tau \leq 2(4\pi \tau)^{-d_{\mathrm{int}}/2}$, a bound on the intrinsic heat kernel that enters the sampling error.
> - $\mathrm{Dev}_{\tau,n}$ — the sampling error of the empirical kernel density at time $\tau$ on $n$ points, the second term of the bound.
> - $\mathrm{vol}(\mathcal{M})$ — the volume of the manifold: the total Riemannian volume of $\mathcal{M}$, which sets the scale of the uniform measure.
> - $A$ — the constant of the ambient-to-intrinsic comparison of Theorem 19: a parameter that fixes the per-layer error $\varepsilon_\tau$ through $C_A$.
> - $C^2$ — the class of twice continuously differentiable functions on $\mathcal{M}$: the smoothness the second bound of the theorem asks of the target.

## Proof

The source proves Theorem 23 in its Appendix C.1.2 (Theorem 39): it splits the difference between the softmax prediction and the heat-smoothed target into three terms, bounds the softmax against the intrinsic descent direction with the per-layer estimate of Theorem 19, and bounds the deviation of the empirical kernel density from $1/\mathrm{vol}(\mathcal{M})$ — and of the empirical descent direction from the population one — by a two-sided Bernstein inequality on the kernel values at the query. The three error terms are the geometric bias $\varepsilon_\tau$, the smoothing bias $\tau\,\lVert \Delta_{\mathcal{M}} f^\star \rVert_\infty$ of the heat semigroup and the sampling error $\mathrm{vol}(\mathcal{M})\,\mathrm{Dev}_{\tau,n}$; the rate follows by choosing $\tau \asymp n^{-2/(d_{\mathrm{int}}+4)}$.

## Remarks

- The rate depends on the intrinsic dimension $d_{\mathrm{int}}$ and not on the ambient dimension $d$: the geometry of the manifold enters only through the constants $t_2$, $C_A$ and $\mathrm{vol}(\mathcal{M})$, and the architecture never needs to know $\mathcal{M}$ — it uses only ambient distances between tokens.
- The diffusion time $\tau$ acts as a bandwidth and induces a bias–variance trade-off: a small $\tau$ reduces the smoothing bias but inflates the sampling error, and the choice $\tau \asymp n^{-2/(d_{\mathrm{int}}+4)}$ balances the three terms.
- The bound holds for the single-layer predictor $f_1$; the source's Theorem 19 transfers guarantees for the normalized intrinsic heat-kernel descent to deeper softmax transformers, and Theorem 23 makes the single-layer case quantitative.
- The condition $n(4\pi \tau)^{d_{\mathrm{int}}/2} \geq \frac{56}{3}\,\mathrm{vol}(\mathcal{M})\log(3/\beta)$ asks that the effective number of neighbours $n\tau^{d_{\mathrm{int}}/2}$ exceed a logarithmic factor, so that the softmax normalizer is bounded below at every query.