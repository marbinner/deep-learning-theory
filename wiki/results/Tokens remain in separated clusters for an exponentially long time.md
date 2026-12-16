---
type: result
summary: "Starting from separated tokens, the self-attention flow keeps every token in its expanded cap and tightens each group for a time at least a constant times the exponential of (1-alpha) times the inverse temperature."
rigor: proved
kind: theorem
provenance: published
source: "[[geshkovski2024dynamic]]"
locator: "Theorem 1.2"
assumes: ["[[Self-attention flow of tokens on the sphere]]", "[[Separated token configuration]]"]
independent-of: [target, initialization, objective, algorithm, regime]
architectures: ["[[Transformers]]"]
about: ["[[Token dynamics as interacting particles]]"]
review: draft
---

Let $N \ge 2$, $d \ge 2$ and $\beta > 1$, and suppose the initial tokens form a [[Separated token configuration|$(\beta,\varepsilon)$-separated configuration]] for some $\varepsilon = \varepsilon(\beta) \in (0, 1/16)$. Consider the [[self-attention flow of tokens on the sphere]] or its unnormalized variant. For any $\mu = \mu(\beta)$ with

$$0 < \mu < 1 - \alpha - O_{\beta,N}\left(\frac{1}{\beta}\right), \qquad \mu(\beta) = \Omega(1),$$

there exist times $T_2 > T_1 > 0$ with

$$T_1 \le 2N \exp(8\varepsilon\beta) + \mathrm{e} N \mu \frac{\beta^{2}}{\beta-1}, \qquad T_2 \ge \frac{\varepsilon}{N}\exp\bigl((1-\alpha)\beta\bigr),$$

such that:

- every token that starts in the cap $C_q(\varepsilon)$ remains in the expanded cap $C_q(2\varepsilon)$ for all $t \in [0, T_2]$;
- for every cap $C_q(2\varepsilon)$ and all $t \in [T_1, T_2]$,

$$\max_{x_i(t), x_j(t) \in C_q(2\varepsilon)} \lVert x_i(t) - x_j(t) \rVert^2 \le 2\exp(-\mu\beta).$$

Thus the tokens first tighten into $k$ groups and then remain near those groups for a time at least of order $\varepsilon N^{-1}\exp((1-\alpha)\beta)$, which is exponential in $\beta$ whenever $1-\alpha$ stays bounded away from zero.

> [!notation]
> - $\mu$ — the exponent of the intra-cluster distance bound, chosen in the interval stated above; the source writes `\lambda`.
> - $T_1$ — an upper bound on the time after which tokens within each cap are exponentially close.
> - $T_2$ — a lower bound on the time up to which tokens stay in their expanded caps.

```quote
#### Theorem 1.2 .

Suppose $d,n\geqslant 2$ and $\beta>1$.
Consider $(x_{i}(0))_{i=1}^{n}\in(\mathbb{S}^{d-1})^{n}$ which is $(\beta,\varepsilon)$-separated for some $\varepsilon=\varepsilon(\beta)\in(0,\frac{1}{16})$.
Let $(x_{i}(\cdot))_{i=1}^{n}\in{C}^{0}(\mathbb{R}_{\geqslant 0};(\mathbb{S}^{d-1})^{n})$ be the unique solution to the corresponding Cauchy problem for (SA) or (USA).
[...]
where $\gamma=\gamma(\beta)>0$ and $\alpha=\alpha(\beta)\in(-1,1)$ are defined in (1.3) and (1.4) respectively. Then there exist $T_{2}>T_{1}>0$ with

$$T_{1}\leqslant 2ne^{8\varepsilon\beta}+en\lambda\frac{\beta^{2}}{\beta-1}\hskip 28.45274pt\text{ and
}\hskip 28.45274ptT_{2}\geqslant\frac{\varepsilon}{n}e^{(1-\alpha)\beta},$$

such that

- 1.

If $x_{i}(0)\in{S}_{q}(\varepsilon)$, then $x_{i}(t)\in{S}_{q}(2\varepsilon)$ for all $t\in[0,T_{2}]$;

- 2.

For all $q\in\{1,\ldots,k\}$,

$$\max_{x_{i}(t),x_{j}(t)\in{S}_{q}(2\varepsilon)}\|x_{i}(t)-x_{j}(t)\|^{2}\leqslant 2e^{-\lambda\beta}$$

(1.7)

for all $t\in[T_{1},T_{2}]$.
```

## Remarks

- The theorem holds for both the normalized and the unnormalized self-attention flow, and for every initial configuration satisfying the separation condition; it is deterministic and makes no genericity assumption.
- The source interprets the result as dynamic metastability: the flow stays near a manifold of $k$-cluster configurations where the interaction energy gradient is exponentially small, and escapes only after an exponentially long time ([[geshkovski2024dynamic]], [[rigollet2025mean]]).
- The bound only describes the metastable window $[T_1, T_2]$; the source says that describing the dynamics beyond the escape time is open (Section 6), and analyzes only a modified unnormalized flow on the circle with collisions enforced ([[geshkovski2024dynamic]]).
