---
type: result
summary: "When the dimension is at least the number of tokens and the initial tokens are uniform on the sphere, the tokens of the self-attention flow converge to a single point exponentially fast, almost surely."
rigor: proved
kind: theorem
provenance: published
source: "[[geshkovski2025mathematical]]"
locator: "Theorem 6.3"
assumes: ["[[Self-attention flow of tokens on the sphere]]", "[[At least as many dimensions as tokens]]", "[[Initial tokens uniform on the sphere]]"]
shows: ["[[Token clustering]]"]
independent-of: [target, initialization, objective, algorithm]
architectures: ["[[Transformers]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

Let $N \ge 1$ and $\beta > 0$, and suppose there are [[at least as many dimensions as tokens]]. If the [[initial tokens uniform on the sphere]] are drawn independently from the uniform distribution, then almost surely there are a point $x^\star \in \mathbb{S}^{d-1}$ and constants $C, \gamma > 0$ such that the tokens of the [[self-attention flow of tokens on the sphere]], and of its unnormalized variant, satisfy

$$\lVert x_i(t) - x^\star \rVert \le C \exp(-\gamma t)$$

for all $i \in [N]$ and $t \ge 0$.

> [!notation]
> - $C$ — the constant of the exponential bound on the distance to the limit.
> - $\gamma$ — the rate of the exponential convergence. The source writes `\lambda`, which this wiki reserves for the strength of a penalty.

```quote
Let $n\geq 1$ and $\beta>0$. Suppose $d\geqslant n$. Consider the unique solution $(x_{i}(\cdot))_{i\in[n]}\in C^{0}(\mathbb{R}_{\geq 0};(\mathbb{S}^{d-1})^{n})$ to the Cauchy problem
for (SA) or (USA), corresponding to an initial sequence of points $(x_{i}(0))_{i\in[n]}\in(\mathbb{S}^{d-1})^{n}$ distributed uniformly at random. Then almost surely there exists $x^{*}\in\mathbb{S}^{d-1}$ and constants $C,\lambda>0$ such that

(6.1)

$$\|x_{i}(t)-x^{*}\|\leq Ce^{-\lambda t}$$

holds for all $i\in[n]$ and $t\geq 0$.
```

## Proof

In the source, the theorem follows from Lemma 6.4, the cone-collapse lemma: if the initial tokens all lie in an open hemisphere, the tokens converge to a point at an exponential rate. The lemma is proved directly, by tracking the token with the smallest inner product with a vector $w$ inside the hemisphere and then the token with the smallest inner product with the limit point, and applying Grönwall's inequality to the resulting differential inequality. That $N$ uniform points on $\mathbb{S}^{d-1}$ lie in an open hemisphere almost surely when $d \ge N$ is the source's own statement before the lemma; it calls this a weak version of Wendel's theorem and says it is easy to see directly, while its Theorem 6.7 states the full Wendel theorem for $d \le n$ and gives the explicit probability that $n$ uniform points lie in a common hemisphere.

## Remarks

- The rate is not uniform in $\beta$: the source's Figure 2 says the exponential decay constant is of order $\exp(-\beta)$, so it degenerates at large inverse temperature, which is the regime in which the source expects a long metastable phase with several clusters.
- The source states the same result when the value matrix is the identity and the query and key matrices are arbitrary.
- The statement needs the initial configuration in an open hemisphere, not only $d \ge N$; the uniform distribution supplies it almost surely, which is why the condition is on the distribution of the initial tokens.
