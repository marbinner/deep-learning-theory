---
type: result
summary: "For a fixed reference distribution and binary verifier reward, the KL-regularized reward tilt multiplies every correct completion by at least one and never lowers expected pass@k."
rigor: proved
kind: proposition
provenance: published
source: "[[wu2025invisible]]"
locator: "Proposition F.1 and Corollary F.2"
assumes: ["[[Pass-fail problems]]", "[[Fixed-reference binary-reward reweighting]]"]
independent-of: [data, architecture, initialization, objective, regime]
quantity: ["[[Coverage of repeated sampling]]"]
about: ["[[Discovery versus reweighting of solutions]]", "[[Diversity under reward optimization]]"]
review: draft
---

Consider [[pass-fail problems]] with a fixed prompt $x$, a finite completion space $\mathcal{Z}$, a fixed reference distribution $\nu(\cdot\mid x)$ and a binary verifier reward $v(x,z)$, with correct set $\mathcal{C}_x$ of reference mass $c=\nu(\mathcal{C}_x\mid x)\in(0,1)$, under [[fixed-reference binary-reward reweighting]]. For every finite $\beta\geq 0$, the tilted distribution $\nu_\beta$ gives the correct set mass

$$\nu_\beta(\mathcal{C}_x\mid x)=\frac{\exp(\beta)c}{1-c+\exp(\beta)c}\geq c.$$

Every correct completion is multiplied by the same factor $\exp(\beta)/(1-c+\exp(\beta)c)\geq 1$, so the exact support and the conditional distribution among correct completions are unchanged; as $\beta\to\infty$, $\nu_\beta(z\mid x)$ tends to $\nu(z\mid x)$ conditioned on $\mathcal{C}_x$. For independent samples from the reference and tilted distributions, the expected [[coverage of repeated sampling|pass@k]] cannot decrease for any $k\geq 1$.

```quote
For a fixed question $x$, consider a finite output space $\mathcal{Y}$, a reference distribution $q$, and reward $R(x,y)\in\{0,1\}$. Let $\mathcal{C}_{x}=\{y:R(x,y)=1\}$ and assume $c=q(\mathcal{C}_{x}\mid x)\in(0,1)$. [...] For any finite $\beta>0$, the same exponential tilt uniquely maximizes the KL-regularized objective $$\mathbb{E}_{\pi}[R(x,y)]-\beta^{-1}\mathrm{KL}(\pi\|q),$$ [...] For the fixed-reference binary-reward tilt and finite $\beta\geq 0$, $$\pi_{\beta}(\mathcal{C}_{x}\mid x)=\frac{e^{\beta}c}{1-c+e^{\beta}c}\geq c.$$ Every correct completion is multiplied by the same factor $e^{\beta}/(1-c+e^{\beta}c)\geq 1$. Exact support and the conditional distribution among correct completions remain unchanged. As $\beta\to\infty$, $$\pi_{\beta}(y\mid x)\longrightarrow\frac{q(y\mid x)\mathbf{1}\{y\in\mathcal{C}_{x}\}}{c}.$$ For independent samples from these distributions, expected pass@k cannot decrease for any $k\geq 1$.
```

## Proof

In the source, the KL projection is shown in the proof of Proposition F.1 and the tilt identity and pass@$k$ monotonicity in the proof of Corollary F.2 (Section F.1).

## Remarks

- The result concerns a fixed reference distribution held throughout, with the reward tilt applied to it; the statement is about that reweighting and not about training a policy. The paper separately reports, from measurements of RLVR training recipes across models, tasks and checkpoints, that the shrinkage of observed support outweighs its expansion at the stated sampling budgets (Sections 2 and 3).
- For a target expected reward $\rho$, the tilt parameter is $\beta=\log(\rho(1-c)/(c(1-\rho)))$ when $c<\rho<1$; if $\rho\le c$ the optimizer is the reference distribution itself (Proposition F.1).
- The source writes the completion as `y` and the tilted distribution as `\pi_\beta`; this note writes $z$ and $\nu_\beta$ because $y$ is a label and $\pi$ is the wiki's circle constant.
- On [[Diversity under reward optimization]]: this proved proposition bounds one direction of the open problem's question (the connection is this wiki's reading of it, not a claim of the source). In the fixed-reference setting, the tilt preserves the exact support of correct completions and their conditional distribution among correct completions, and cannot lower expected pass@k for independent samples, so no correct completion becomes unsamplable and no coverage is lost by a reweighting of that kind. The bound covers only the fixed-reference tilt and not on-policy training dynamics; the paper's own measurements of RLVR training recipes across models, tasks and checkpoints separately report that the shrinkage of observed support outweighs its expansion (Sections 2 and 3).
