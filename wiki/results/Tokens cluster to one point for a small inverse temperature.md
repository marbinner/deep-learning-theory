---
type: result
summary: "When the inverse temperature is at most a numerical constant over the number of tokens, the tokens of the self-attention flow converge to a single point for almost every initial configuration."
rigor: proved
kind: theorem
provenance: published
source: "[[geshkovski2025mathematical]]"
locator: "Theorem 4.3"
assumes: ["[[Self-attention flow of tokens on the sphere]]", "[[Small inverse temperature]]", "[[Almost every initial token configuration]]", "[[Depth to infinity]]"]
shows: ["[[Token clustering]]"]
independent-of: [target, initialization, objective, algorithm]
architectures: ["[[Transformers]]"]
review: draft
---

For every $d, N \ge 2$, under [[small inverse temperature]] there is a set of initial configurations of full Lebesgue measure such that the tokens of the [[self-attention flow of tokens on the sphere]], and of its unnormalized variant, converge to a single point: for each such configuration there is $x^\star \in \mathbb{S}^{d-1}$ with

$$\lim_{t \to \infty} x_i(t) = x^\star$$

for all $i \in [N]$. When $d = 2$ the same conclusion holds whenever $\beta \le 1$.

```quote
Fix $d,n\geq 2$. There exists a numerical constant $C>0$ such that whenever

$$\beta\leq Cn^{-1}$$

the following holds.
For Lebesgue almost any $(x_{i}(0))_{i\in[n]}\in(\mathbb{S}^{d-1})^{n}$, there exists $x^{*}\in\mathbb{S}^{d-1}$ such that the solution $(x_{i}(\cdot))_{i\in[n]}\in C^{0}(\mathbb{R}_{\geq 0};(\mathbb{S}^{d-1})^{n})$ to the corresponding Cauchy problem for (SA) (resp. for (USA)) satisfies

$$\lim_{t\to+\infty}x_{i}(t)=x^{*}$$

for all $i\in[n]$.

Moreover, when $d=2$ one can take $\beta\leq 1$ and the same conclusion holds.
```

## Proof

In the source, Appendix C, by the gradient-flow structure of the case in which the query and key matrices have identity product: the flow is the gradient flow of the interaction energy for a modified metric, and the Łojasiewicz theorem together with the genericity of the initial configuration gives convergence. The source first proves the statement for small $\beta$ by a perturbation of the case $\beta = 0$ (Theorem 4.2) and then sharpens the range to $\beta \le \kappa/N$.

## Remarks

- The statement holds for the normalized and the unnormalized flow, as the source writes "(SA) (resp. for (USA))".
- The constant $\kappa$ is numerical and not explicit; the source's Theorem 4.2 gives the weaker statement that the probability of converging to one cluster tends to one as $\beta \to 0$, for arbitrary query and key matrices with the value matrix the identity.
- The case $d = 2$ needs no bound on $N$: the bound $\beta \le 1$ is the improvement the source attributes to a recent paper.
