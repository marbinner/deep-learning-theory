---
type: result
summary: "Under a linear structural equation model with linear general position, a representation invariant across at least d − r + d/r training environments is invariant across every environment."
rigor: proved
kind: theorem
provenance: published
source: "[[arjovsky2019invariant]]"
locator: "Theorem 9"
assumes: ["[[Two training environments with a shared invariant correlation and a varying one]]"]
independent-of: [target, initialization, objective, algorithm]
uses: ["[[Invariant predictor (definition)]]"]
review: draft
---

Consider a structural equation model in which the label is generated linearly from a latent causal variable $Z_1$,

$$Y^e = Z_1^e \cdot \gamma + \varepsilon^e, \qquad \mathbb{E}[\varepsilon^e] = 0, \qquad Z_1^e \perp \varepsilon^e,$$

the inputs are an invertible-in-the-first-component function of the latent variables, $X^e = G(Z_1^e, Z_2^e)$ with the $Z_1$-component of $G$ invertible, and the representation $\Phi$ has rank $r > 0$. If the training environments lie in *linear general position of degree* $r$ — Assumption 8 of the source requires strictly more than $d - r + \frac{d}{r}$ of them, $|\mathcal{E}_{\text{tr}}| > d - r + \frac{d}{r}$ — and the representation is invariant across the training environments, $\Phi\,\mathbb{E}_{X^e}[X^e X^{e\top}]\Phi^\top w = \Phi\,\mathbb{E}_{X^e,Y^e}[X^e Y^e]$ for all of them, then, if at least $d - r + \frac{d}{r}$ training environments lie in linear general position of degree $r$, $\Phi$ elicits the invariant predictor $\Phi^\top w$ for every environment. The theorem is the reason invariance is the right objective: under these conditions, invariance across the training environments is not an accident of them but the invariance that generalizes.

```quote
If one finds a representation $\Phi$ of rank $r$ eliciting an invariant predictor $w\circ\Phi$ across ${\mathcal{E}_{\text{tr}}}$, and ${\mathcal{E}_{\text{tr}}}$ lie in linear general position of degree $r$, then $w\circ\Phi$ is invariant across ${\mathcal{E}_{\text{all}}}$.
```

> [!notation]
> - $Z_1, Z_2$ — the latent variables: $Z_1$ the causal one the label is generated from, $Z_2$ the non-causal one whose correlation with the label varies across environments.
> - $\gamma$ — the coefficient of the causal variable in the equation of the label; the invariant predictor of the framework.
> - $\varepsilon^e$ — the noise of the label in environment $e$; independent of $Z_1$.
> - $G$ — the function that maps the latent variables to the observed inputs; its $Z_1$-component is invertible, as the source states in its own symbol $S$, which the wiki reserves for the training sample.
> - $\Phi$ — the data representation, a map from the input space $\mathcal{X}$ to a representation space of rank $r$; $d$ the dimension of the input space. The wiki reserves $\mathcal{H}$ for the reproducing kernel Hilbert space of a kernel, so this note does not use it.
> - $r$ — the rank of the representation $\Phi$; the degree of the linear general position of the training environments.
> - $Z$ — a latent variable of the structural equation model, as in $Z_1$ and $Z_2$.

## Proof

In the source, Appendix B.3: an invariant predictor's optimality conditions across environments, combined with the linear general position of Assumption 8, force the representation to pick out the causal variable up to the invariant correlation; the scrambled setups where $G \neq I$ are handled by the invertibility of the $Z_1$-component of $G$.

## Remarks

- The theorem is linear and needs the noise of the label to be independent of the causal variable; the source notes that these assumptions also appear in the ICP work it builds on.
- The number of training environments required grows with the dimension of the representation: $d - r + d/r$ is smallest at $r = d$ and grows as $r$ shrinks, so a representation that destroys information needs more environments. The source calls this pessimistic.
- The theorem covers the linear case only; the Colored MNIST experiment of [[Invariant risk minimization fixes the Colored MNIST shortcut]] is nonlinear and is not covered by it. The source states that it could not phrase a "nonlinear general position" assumption and prove it holds almost everywhere, as Theorem 10 does for the linear case.
- The statement is what makes the [[Shortcut learning]] page's remedy precise: under these conditions, discarding the correlations that vary across environments is not only safe but necessary for generalization.